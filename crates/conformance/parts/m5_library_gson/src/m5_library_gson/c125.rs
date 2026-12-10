#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "constructorConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/concurrent/ConcurrentHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/concurrent/ConcurrentHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "adapterFactoryMap", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/JsonAdapter"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/annotations/JsonAdapter")?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c125::m1, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s1a)?.r();
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l4a.clone();
s5i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "getTypeAdapter", "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/annotations/JsonAdapter;Z)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l2i = s0i;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m19, &[Value::R(s1a.clone())]))?.r();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/ConstructorConstructor", "get", "(Lcom/google/gson/reflect/TypeToken;Z)Lcom/google/gson/internal/ObjectConstructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut l3a: Ref = None;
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
s0a = rt.get_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "adapterFactoryMap", "Ljava/util/concurrent/ConcurrentMap;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/concurrent/ConcurrentMap", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
pc = 24; continue 'run;
}
23 => {
s0a = l2a.clone();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "com/google/gson/annotations/JsonAdapter", "value", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c125::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l6a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "com/google/gson/annotations/JsonAdapter", "nullSafe", "()Z", &[Value::R(s0a.clone())])?.i();
l8i = s0i;
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/TypeAdapter"));
if s0i == 0 { pc = 40; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapter")?;
l7a = s0a.take();
pc = 238; continue 'run;
}
40 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/TypeAdapterFactory"));
if s0i == 0 { pc = 86; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory")?;
l9a = s0a.take();
s0i = l5i;
if s0i == 0 { pc = 72; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2a = l9a.clone();
s0a = rt.enter(crate::m5_library_gson::c125::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l9a = s0a.take();
pc = 72; continue 'run;
}
72 => {
s0a = l9a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/TypeAdapterFactory", "create", "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
pc = 238; continue 'run;
}
86 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonSerializer"));
if s0i != 0 { pc = 102; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonDeserializer"));
if s0i == 0 { pc = 187; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonSerializer"));
if s0i == 0 { pc = 118; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonSerializer")?;
pc = 119; continue 'run;
}
118 => {
s0a = None;
pc = 119; continue 'run;
}
119 => {
l9a = s0a.take();
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonDeserializer"));
if s0i == 0 { pc = 137; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = l6a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonDeserializer")?;
pc = 138; continue 'run;
}
137 => {
s0a = None;
pc = 138; continue 'run;
}
138 => {
l10a = s0a.take();
s0i = l5i;
if s0i == 0 { pc = 153; continue 'run; }
pc = 145; continue 'run;
}
145 => {
s0a = rt.get_static("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "TREE_TYPE_CLASS_DUMMY_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
l11a = s0a.take();
pc = 158; continue 'run;
}
153 => {
s0a = rt.get_static("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "TREE_TYPE_FIELD_DUMMY_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
l11a = s0a.take();
pc = 158; continue 'run;
}
158 => {
s0a = rt.new_object("com/google/gson/internal/bind/TreeTypeAdapter")?;
s1a = s0a.clone(); 
s2a = l9a.clone();
s3a = l10a.clone();
s4a = l2a.clone();
s5a = l3a.clone();
s6a = l11a.clone();
s7i = l8i;
rt.enter(crate::m5_library_gson::c153::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::I(s7i)])?;
l12a = s0a.take();
s0a = l12a.clone();
l7a = s0a.take();
s0i = 0i32;
l8i = s0i;
pc = 238; continue 'run;
}
187 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid attempt to bind an instance of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" as a @JsonAdapter for "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(". @JsonAdapter value must be a TypeAdapter, TypeAdapterFactory, JsonSerializer or JsonDeserializer."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
238 => {
s0a = l7a.clone();
if s0a.is_none() { pc = 255; continue 'run; }
pc = 243; continue 'run;
}
243 => {
s0i = l8i;
if s0i == 0 { pc = 255; continue 'run; }
pc = 248; continue 'run;
}
248 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 255; continue 'run;
}
255 => {
s0a = l7a.clone();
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "TREE_TYPE_CLASS_DUMMY_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 19; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
19 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "adapterFactoryMap", "Ljava/util/concurrent/ConcurrentMap;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/concurrent/ConcurrentMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory")?;
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 56; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l4a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 54; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 1i32;
pc = 55; continue 'run;
}
54 => {
s0i = 0i32;
pc = 55; continue 'run;
}
55 => {
return Ok(Value::I(s0i));
}
56 => {
s0a = l3a.clone();
s0a = rt.init("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c125::m1, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/annotations/JsonAdapter", "value", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = Some(Obj::class("com/google/gson/TypeAdapterFactory"));
s1a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 90; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
90 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s0a)?.r();
s1a = l6a.clone();
s0a = rt.init("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c125::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory")?;
l8a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l8a.clone();
s0a = rt.enter(crate::m5_library_gson::c125::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 123; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0i = 1i32;
pc = 124; continue 'run;
}
123 => {
s0i = 0i32;
pc = 124; continue 'run;
}
124 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory$DummyTypeAdapterFactory")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m5_library_gson::c124::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "TREE_TYPE_CLASS_DUMMY_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory$DummyTypeAdapterFactory")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m5_library_gson::c124::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "TREE_TYPE_FIELD_DUMMY_FACTORY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotation", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/annotations/JsonAdapter;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;)Lcom/google/gson/annotations/JsonAdapter;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAdapter", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/internal/ConstructorConstructor;Ljava/lang/Class<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "putFactoryAndGetCurrent", descriptor: "(Ljava/lang/Class;Lcom/google/gson/TypeAdapterFactory;)Lcom/google/gson/TypeAdapterFactory;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/Class<*>;Lcom/google/gson/TypeAdapterFactory;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "getTypeAdapter", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/annotations/JsonAdapter;Z)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<*>;Lcom/google/gson/annotations/JsonAdapter;Z)Lcom/google/gson/TypeAdapter<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isClassJsonAdapterFactory", descriptor: "(Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/TypeAdapterFactory;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/reflect/TypeToken<*>;Lcom/google/gson/TypeAdapterFactory;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TREE_TYPE_CLASS_DUMMY_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TREE_TYPE_FIELD_DUMMY_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "constructorConstructor", descriptor: "Lcom/google/gson/internal/ConstructorConstructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "adapterFactoryMap", descriptor: "Ljava/util/concurrent/ConcurrentMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/concurrent/ConcurrentMap<Ljava/lang/Class<*>;Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
