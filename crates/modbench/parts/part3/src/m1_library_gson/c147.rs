#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m1_library_gson::c143::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "componentIndices", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m13, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", &s0a, Value::R(s1a.clone()))?;
s0i = l3i;
if s0i == 0 { pc = 39; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = None;
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s1a)?.r();
rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m1_library_gson::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 46; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s0a)?.r();
rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m2, &[Value::R(s0a.clone())]))?;
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m11, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 55; continue 'run;
}
55 => {
s0i = l5i;
s1a = l4a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 89; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "componentIndices", "Ljava/util/Map;", &s0a)?.r();
s1a = l4a.clone();
s2i = l5i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2i = l5i;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5i = l5i.wrapping_add(1i32);
pc = 55; continue 'run;
}
89 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "getParameterTypes", "()[Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s1i = rt.array_length(&s1a)?;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructorArgsDefaults", &s0a, Value::R(s1a.clone()))?;
s0i = 0i32;
l6i = s0i;
pc = 111; continue 'run;
}
111 => {
s0i = l6i;
s1a = l5a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 145; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructorArgsDefaults", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l6i;
s2a = rt.get_static("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "PRIMITIVE_DEFAULTS", "Ljava/util/Map;")?.r();
s3a = l5a.clone();
s4i = l6i;
s3a = rt.array_load(&s3a, s4i)?.r();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l6i = l6i.wrapping_add(1i32);
pc = 111; continue 'run;
}
145 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
s2j = 0i64;
s2a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s2j)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
s2f = f32::from_bits(0x0);
s2a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s2f)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
s2d = f64::from_bits(0x0);
s2a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s2d)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
s2i = 0i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructorArgsDefaults", "[Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "componentIndices", "Ljava/util/Map;", &s0a)?.r();
s1a = l3a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "fieldName", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 73; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Could not find the index in the constructor '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s3a)?.r();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m5, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' for field with name '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "fieldName", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("', unable to determine which argument in the constructor the field corresponds to. This is unexpected behavior, as we expect the RecordComponents to have the same names as the fields in the Java class, and that the order of the RecordComponents is the same as the order of the canonical constructor parameters."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
73 => {
s0a = l3a.clone();
s1a = l2a.clone();
s2a = l4a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "readIntoArray", "(Lcom/google/gson/stream/JsonReader;I[Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::Void);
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
s0a = match rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m14, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed to invoke constructor '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s3a)?.r();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m5, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' with args "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
62 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed to invoke constructor '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "constructor", "Ljava/lang/reflect/Constructor;", &s3a)?.r();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m5, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' with args "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/reflect/InvocationTargetException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s3a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 9; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 15; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 15; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 62; continue 'run; } return Err(thrown); }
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
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "finalize", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
s2a = l2a.clone();
s3a = l3a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "readField", "([Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "createAccumulator", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter").and_then(|()| rt.enter(crate::m1_library_gson::c147::m1, &[]))?.r();
rt.put_static("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter", "PRIMITIVE_DEFAULTS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter",
    super_name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Class;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<TT;>;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "primitiveDefaults", descriptor: "()Ljava/util/Map;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("()Ljava/util/Map<Ljava/lang/Class<*>;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAccumulator", descriptor: "()[Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readField", descriptor: "([Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "finalize", descriptor: "([Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("([Ljava/lang/Object;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "finalize", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readField", descriptor: "(Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createAccumulator", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "PRIMITIVE_DEFAULTS", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/util/Map<Ljava/lang/Class<*>;Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "constructor", descriptor: "Ljava/lang/reflect/Constructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/reflect/Constructor<TT;>;"), annotations: &[] } }, FieldInfo { name: "constructorArgsDefaults", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "componentIndices", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/String;Ljava/lang/Integer;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter<TT;[Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
