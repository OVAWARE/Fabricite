#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType")?;
rt.put_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1a = rt.new_object("java/text/SimpleDateFormat")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
s4a = rt.get_static("java/util/Locale", "US", "Ljava/util/Locale;")?.r();
rt.invoke(Call::Special, "java/text/SimpleDateFormat", "<init>", "(Ljava/lang/String;Ljava/util/Locale;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/util/Locale", "getDefault", "()Ljava/util/Locale;", &[])?.r();
s1a = rt.get_static("java/util/Locale", "US", "Ljava/util/Locale;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Locale", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 77; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1a = rt.new_object("java/text/SimpleDateFormat")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.invoke(Call::Special, "java/text/SimpleDateFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 77; continue 'run;
}
77 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType")?;
rt.put_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1i = l2i;
s2i = l3i;
s3a = rt.get_static("java/util/Locale", "US", "Ljava/util/Locale;")?.r();
s1a = rt.invoke(Call::Static, "java/text/DateFormat", "getDateTimeInstance", "(IILjava/util/Locale;)Ljava/text/DateFormat;", &[Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/util/Locale", "getDefault", "()Ljava/util/Locale;", &[])?.r();
s1a = rt.get_static("java/util/Locale", "US", "Ljava/util/Locale;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Locale", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 71; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1i = l2i;
s2i = l3i;
s1a = rt.invoke(Call::Static, "java/text/DateFormat", "getDateTimeInstance", "(II)Ljava/text/DateFormat;", &[Value::I(s1i), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 71; continue 'run;
}
71 => {
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m1_library_gson::c66::m5, &[]))?.i();
if s0i == 0 { pc = 92; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1i = l2i;
s2i = l3i;
s1a = rt.init("com/google/gson/internal/PreJava9DateFormatProvider").and_then(|()| rt.enter(crate::m1_library_gson::c80::m1, &[Value::I(s1i), Value::I(s2i)]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 92; continue 'run;
}
92 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/text/DateFormat")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1a = s0a.clone(); 
l5a = s1a.take();
s0a = l3a.clone();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/text/DateFormat", "format", "(Ljava/util/Date;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l5a.clone();
pc = 53; continue 'run;
}
45 => {
l6a = s0a.take();
s0a = l5a.clone();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
53 => {
s0a = l1a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "value", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 45; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m1_library_gson::c104::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateType", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "deserialize", "(Ljava/util/Date;)Ljava/util/Date;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 99; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/text/DateFormat") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "java/text/DateFormat", "getTimeZone", "()Ljava/util/TimeZone;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l5a.clone();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/text/DateFormat", "parse", "(Ljava/lang/String;)Ljava/util/Date;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l7a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
match rt.invoke(Call::Virtual, "java/text/DateFormat", "setTimeZone", "(Ljava/util/TimeZone;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l3a.clone();
s0a = l7a.clone();
return Ok(Value::R(s0a.clone()));
}
72 => {
l7a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
match rt.invoke(Call::Virtual, "java/text/DateFormat", "setTimeZone", "(Ljava/util/TimeZone;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 96; continue 'run;
}
84 => {
l8a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
match rt.invoke(Call::Virtual, "java/text/DateFormat", "setTimeZone", "(Ljava/util/TimeZone;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741826; continue 'run; }
}
96 => {
pc = 23; continue 'run;
}
99 => {
s0a = l3a.clone();
pc = 111; continue 'run;
}
104 => {
l9a = s0a.take();
s0a = l3a.clone();
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
111 => {
s0a = l2a.clone();
s1a = match rt.new_object("java/text/ParsePosition") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
match rt.invoke(Call::Special, "java/text/ParsePosition", "<init>", "(I)V", &[Value::R(s2a.clone()), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
124 => {
l3a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed parsing '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' as Date; at path "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getPreviousPath", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
rt.enter(crate::m1_library_gson::c29::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 104; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/text/ParseException") { s0a = Some(thrown.0); pc = 72; continue 'run; } s0a = Some(thrown.0); pc = 84; continue 'run; }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 104; continue 'run; }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/text/ParseException") { s0a = Some(thrown.0); pc = 124; continue 'run; } return Err(thrown); }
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter", "dateFormats", "Ljava/util/List;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/text/DateFormat")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/text/SimpleDateFormat"));
if s0i == 0 { pc = 52; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("DefaultDateTypeAdapter("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/text/SimpleDateFormat")?;
s1a = rt.invoke(Call::Virtual, "java/text/SimpleDateFormat", "toPattern", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 41i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("DefaultDateTypeAdapter("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 41i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Date;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.check_cast(s2a.take(), "java/util/Date")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Date;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = l3i;
rt.enter(crate::m1_library_gson::c104::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s2a = l2a.clone();
rt.enter(crate::m1_library_gson::c104::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/DefaultDateTypeAdapter$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c101::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/DefaultDateTypeAdapter", "DEFAULT_STYLE_FACTORY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/DefaultDateTypeAdapter",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<TT;>;Ljava/lang/String;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;II)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<TT;>;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Date;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Date;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "deserializeToDate", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Date;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;IILcom/google/gson/internal/bind/DefaultDateTypeAdapter$1;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;Ljava/lang/String;Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$1;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "SIMPLE_NAME", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("DefaultDateTypeAdapter")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_STYLE_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "dateType", descriptor: "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<TT;>;"), annotations: &[] } }, FieldInfo { name: "dateFormats", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Ljava/text/DateFormat;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<T:Ljava/util/Date;>Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] },
    record: &[],
};
