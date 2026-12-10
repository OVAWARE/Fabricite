#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "constructorConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "fieldNamingPolicy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "excluder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "jsonAdapterFactory", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "reflectionFilters", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "excluder", "Lcom/google/gson/internal/Excluder;", &s0a)?.r();
s1a = l1a.clone();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "excludeField", "(Ljava/lang/reflect/Field;Z)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i != 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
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
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/SerializedName"));
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/annotations/SerializedName")?;
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 41; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "fieldNamingPolicy", "Lcom/google/gson/FieldNamingStrategy;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/FieldNamingStrategy", "translateName", "(Ljava/lang/reflect/Field;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "fieldNamingPolicy", "Lcom/google/gson/FieldNamingStrategy;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/FieldNamingStrategy", "alternateNames", "(Ljava/lang/reflect/Field;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 60; continue 'run;
}
41 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/annotations/SerializedName", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/annotations/SerializedName", "alternate", "()[Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 60; continue 'run;
}
60 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 74; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
74 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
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
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8i: i32 = 0i32;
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
s0a = Some(Obj::class("java/lang/Object"));
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l3a.clone();
s0i = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m8, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m1_library_gson::c141::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "reflectionFilters", "Ljava/util/List;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.init("com/google/gson/internal/ReflectionAccessFilterHelper").and_then(|()| rt.enter(crate::m1_library_gson::c86::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "BLOCK_ALL", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 82; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("ReflectionAccessFilter does not permit using reflection for "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(". Register a TypeAdapter for this type or adjust the access filter."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
82 => {
s0a = l4a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "BLOCK_INACCESSIBLE", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 94; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0i = 1i32;
pc = 95; continue 'run;
}
94 => {
s0i = 0i32;
pc = 95; continue 'run;
}
95 => {
l5i = s0i;
s0a = l3a.clone();
s0i = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m10, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 129; continue 'run; }
pc = 104; continue 'run;
}
104 => {
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$RecordAdapter")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l0a.clone();
s4a = l1a.clone();
s5a = l2a.clone();
s6a = l3a.clone();
s7i = l5i;
s8i = 1i32;
s3a = rt.enter(crate::m1_library_gson::c148::m7, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::I(s7i), Value::I(s8i)])?.r();
s4i = l5i;
rt.enter(crate::m1_library_gson::c147::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
l6a = s0a.take();
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
129 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s0a)?.r();
s1a = l2a.clone();
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/ConstructorConstructor", "get", "(Lcom/google/gson/reflect/TypeToken;Z)Lcom/google/gson/internal/ObjectConstructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l6a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldReflectionAdapter")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s3a = l0a.clone();
s4a = l1a.clone();
s5a = l2a.clone();
s6a = l3a.clone();
s7i = l5i;
s8i = 0i32;
s3a = rt.enter(crate::m1_library_gson::c148::m7, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::I(s7i), Value::I(s8i)])?.r();
rt.enter(crate::m1_library_gson::c145::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/Member")?;
s1i = rt.invoke(Call::Interface, "java/lang/reflect/Member", "getModifiers", "()I", &[Value::R(s1a.clone())])?.i();
s1i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s1i)])?.i();
if s1i == 0 { pc = 20; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s1a = None;
pc = 21; continue 'run;
}
20 => {
s1a = l0a.clone();
pc = 21; continue 'run;
}
21 => {
s0i = rt.init("com/google/gson/internal/ReflectionAccessFilterHelper").and_then(|()| rt.enter(crate::m1_library_gson::c86::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 60; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m3, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not accessible and ReflectionAccessFilter does not permit making it accessible. Register a TypeAdapter for the declaring type, adjust the access filter or increase the visibility of the element and its declaring type."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
60 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13i: i32 = 0i32;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s10i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6i = args.get(6).map_or(0i32, |value| value.i());
    l7i = args.get(7).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/google/gson/internal/Primitives").and_then(|()| rt.enter(crate::m1_library_gson::c81::m1, &[Value::R(s0a.clone())]))?.i();
l8i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
l9i = s0i;
s0i = l9i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l9i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isFinal", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0i = 1i32;
pc = 37; continue 'run;
}
36 => {
s0i = 0i32;
pc = 37; continue 'run;
}
37 => {
l10i = s0i;
s0a = l2a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/JsonAdapter"));
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/annotations/JsonAdapter")?;
l11a = s0a.take();
s0a = None;
l12a = s0a.take();
s0a = l11a.clone();
if s0a.is_none() { pc = 77; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "jsonAdapterFactory", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s1a)?.r();
s2a = l1a.clone();
s3a = l5a.clone();
s4a = l11a.clone();
s5i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "getTypeAdapter", "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/annotations/JsonAdapter;Z)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.r();
l12a = s0a.take();
pc = 77; continue 'run;
}
77 => {
s0a = l12a.clone();
if s0a.is_none() { pc = 86; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = 1i32;
pc = 87; continue 'run;
}
86 => {
s0i = 0i32;
pc = 87; continue 'run;
}
87 => {
l13i = s0i;
s0a = l12a.clone();
if s0a.is_some() { pc = 102; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l1a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l12a = s0a.take();
pc = 102; continue 'run;
}
102 => {
s0a = l12a.clone();
l14a = s0a.take();
s0i = l6i;
if s0i == 0 { pc = 141; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0i = l13i;
if s0i == 0 { pc = 121; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l14a.clone();
pc = 136; continue 'run;
}
121 => {
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l14a.clone();
s4a = l5a.clone();
s4a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m1_library_gson::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
pc = 136; continue 'run;
}
136 => {
l15a = s0a.take();
pc = 145; continue 'run;
}
141 => {
s0a = l14a.clone();
l15a = s0a.take();
pc = 145; continue 'run;
}
145 => {
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l4a.clone();
s4a = l2a.clone();
s5i = l7i;
s6a = l3a.clone();
s7a = l15a.clone();
s8a = l14a.clone();
s9i = l8i;
s10i = l10i;
rt.enter(crate::m1_library_gson::c142::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::I(s9i), Value::I(s10i)])?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Class "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" declares multiple JSON fields named '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'; conflict is caused by fields "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m4, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" and "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m4, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("\nSee "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("duplicate-fields"));
s3a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m1_library_gson::c91::m1, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l14i: i32 = 0i32;
let mut l15i: i32 = 0i32;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l19a: Ref = None;
let mut l1a: Ref = None;
let mut l20a: Ref = None;
let mut l21a: Ref = None;
let mut l22a: Ref = None;
let mut l23a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "EMPTY", "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;")?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l7a = s0a.take();
s0a = l3a.clone();
l8a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/lang/Object"));
if Rt::strings_equal(&s0a, &s1a) { pc = 515; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l3a.clone();
s1a = l8a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 133; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l9a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 133; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory", "reflectionFilters", "Ljava/util/List;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.init("com/google/gson/internal/ReflectionAccessFilterHelper").and_then(|()| rt.enter(crate::m1_library_gson::c86::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l10a = s0a.take();
s0a = l10a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "BLOCK_ALL", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 118; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("ReflectionAccessFilter does not permit using reflection for "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" (supertype of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l8a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("). Register a TypeAdapter for this type or adjust the access filter."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
118 => {
s0a = l10a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "BLOCK_INACCESSIBLE", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 130; continue 'run; }
pc = 126; continue 'run;
}
126 => {
s0i = 1i32;
pc = 131; continue 'run;
}
130 => {
s0i = 0i32;
pc = 131; continue 'run;
}
131 => {
l4i = s0i;
pc = 133; continue 'run;
}
133 => {
s0a = l9a.clone();
l10a = s0a.take();
s0a = l10a.clone();
s0i = rt.array_length(&s0a)?;
l11i = s0i;
s0i = 0i32;
l12i = s0i;
pc = 145; continue 'run;
}
145 => {
s0i = l12i;
s1i = l11i;
if s0i >= s1i { pc = 491; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = l10a.clone();
s1i = l12i;
s0a = rt.array_load(&s0a, s1i)?.r();
l13a = s0a.take();
s0a = l0a.clone();
s1a = l13a.clone();
s2i = 1i32;
s0i = rt.enter(crate::m1_library_gson::c148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l14i = s0i;
s0a = l0a.clone();
s1a = l13a.clone();
s2i = 0i32;
s0i = rt.enter(crate::m1_library_gson::c148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l15i = s0i;
s0i = l14i;
if s0i != 0 { pc = 190; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0i = l15i;
if s0i != 0 { pc = 190; continue 'run; }
pc = 187; continue 'run;
}
187 => {
pc = 485; continue 'run;
}
190 => {
s0a = None;
l16a = s0a.take();
s0i = l5i;
if s0i == 0 { pc = 296; continue 'run; }
pc = 198; continue 'run;
}
198 => {
s0a = l13a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 215; continue 'run; }
pc = 209; continue 'run;
}
209 => {
s0i = 0i32;
l15i = s0i;
pc = 296; continue 'run;
}
215 => {
s0a = l3a.clone();
s1a = l13a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l16a = s0a.take();
s0i = l4i;
if s0i != 0 { pc = 233; continue 'run; }
pc = 228; continue 'run;
}
228 => {
s0a = l16a.clone();
rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m2, &[Value::R(s0a.clone())]))?;
pc = 233; continue 'run;
}
233 => {
s0a = l16a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/SerializedName"));
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
if s0a.is_none() { pc = 296; continue 'run; }
pc = 243; continue 'run;
}
243 => {
s0a = l13a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/SerializedName"));
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
if s0a.is_some() { pc = 296; continue 'run; }
pc = 253; continue 'run;
}
253 => {
s0a = l16a.clone();
s1i = 0i32;
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m3, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l17a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("@SerializedName on "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l17a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not supported"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
296 => {
s0i = l4i;
if s0i != 0 { pc = 311; continue 'run; }
pc = 301; continue 'run;
}
301 => {
s0a = l16a.clone();
if s0a.is_some() { pc = 311; continue 'run; }
pc = 306; continue 'run;
}
306 => {
s0a = l13a.clone();
rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m2, &[Value::R(s0a.clone())]))?;
pc = 311; continue 'run;
}
311 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s2a = l13a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getGenericType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l17a = s0a.take();
s0a = l0a.clone();
s1a = l13a.clone();
s0a = rt.enter(crate::m1_library_gson::c148::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l18a = s0a.take();
s0a = l18a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l19a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l13a.clone();
s3a = l16a.clone();
s4a = l19a.clone();
s5a = l17a.clone();
s5a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m1_library_gson::c212::m18, &[Value::R(s5a.clone())]))?.r();
s6i = l14i;
s7i = l4i;
s0a = rt.enter(crate::m1_library_gson::c148::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)])?.r();
l20a = s0a.take();
s0i = l15i;
if s0i == 0 { pc = 444; continue 'run; }
pc = 374; continue 'run;
}
374 => {
s0a = l18a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l21a = s0a.take();
pc = 383; continue 'run;
}
383 => {
s0a = l21a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 444; continue 'run; }
pc = 393; continue 'run;
}
393 => {
s0a = l21a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l22a = s0a.take();
s0a = l6a.clone();
s1a = l22a.clone();
s2a = l20a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField")?;
l23a = s0a.take();
s0a = l23a.clone();
if s0a.is_none() { pc = 441; continue 'run; }
pc = 426; continue 'run;
}
426 => {
s0a = l8a.clone();
s1a = l22a.clone();
s2a = l23a.clone();
s2a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "field", "Ljava/lang/reflect/Field;", &s2a)?.r();
s3a = l13a.clone();
s0a = rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m1_library_gson::c148::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
441 => {
pc = 383; continue 'run;
}
444 => {
s0i = l14i;
if s0i == 0 { pc = 485; continue 'run; }
pc = 449; continue 'run;
}
449 => {
s0a = l7a.clone();
s1a = l19a.clone();
s2a = l20a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField")?;
l21a = s0a.take();
s0a = l21a.clone();
if s0a.is_none() { pc = 485; continue 'run; }
pc = 470; continue 'run;
}
470 => {
s0a = l8a.clone();
s1a = l19a.clone();
s2a = l21a.clone();
s2a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "field", "Ljava/lang/reflect/Field;", &s2a)?.r();
s3a = l13a.clone();
s0a = rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m1_library_gson::c148::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
485 => {
l12i = l12i.wrapping_add(1i32);
pc = 145; continue 'run;
}
491 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s2a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m1_library_gson::c212::m18, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 32; continue 'run;
}
515 => {
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s3a = rt.new_object("java/util/ArrayList")?;
s4a = s3a.clone(); 
s5a = l7a.clone();
s5a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s5a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(crate::m1_library_gson::c146::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m1_library_gson::c148::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/FieldNamingStrategy;Lcom/google/gson/internal/Excluder;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/FieldNamingStrategy;Lcom/google/gson/internal/Excluder;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;Ljava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "includeField", descriptor: "(Ljava/lang/reflect/Field;Z)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFieldNames", descriptor: "(Ljava/lang/reflect/Field;)Ljava/util/List;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/Field;)Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "checkAccessible", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/AccessibleObject;)V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<M:Ljava/lang/reflect/AccessibleObject;:Ljava/lang/reflect/Member;>(Ljava/lang/Object;TM;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "createBoundField", descriptor: "(Lcom/google/gson/Gson;Ljava/lang/reflect/Field;Ljava/lang/reflect/Method;Ljava/lang/String;Lcom/google/gson/reflect/TypeToken;ZZ)Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/Gson;Ljava/lang/reflect/Field;Ljava/lang/reflect/Method;Ljava/lang/String;Lcom/google/gson/reflect/TypeToken<*>;ZZ)Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;"), annotations: &[] }, default: None },
        MethodInfo { name: "createDuplicateFieldException", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/reflect/Field;Ljava/lang/reflect/Field;)Ljava/lang/IllegalArgumentException;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;Ljava/lang/reflect/Field;Ljava/lang/reflect/Field;)Ljava/lang/IllegalArgumentException;"), annotations: &[] }, default: None },
        MethodInfo { name: "getBoundFields", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Ljava/lang/Class;ZZ)Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<*>;Ljava/lang/Class<*>;ZZ)Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;"), annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/AccessibleObject;)V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "constructorConstructor", descriptor: "Lcom/google/gson/internal/ConstructorConstructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "fieldNamingPolicy", descriptor: "Lcom/google/gson/FieldNamingStrategy;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "excluder", descriptor: "Lcom/google/gson/internal/Excluder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "jsonAdapterFactory", descriptor: "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "reflectionFilters", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
