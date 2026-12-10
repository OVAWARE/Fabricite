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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/VarMap", "map", &s0a, Value::R(s1a.clone()))?;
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
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/VarMap", "map", &s0a, Value::R(s1a.clone()))?;
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l4a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 102; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("The given type ["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("] is inconsistent: it has "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3i = rt.array_length(&s3a)?;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" arguments instead of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l4a.clone();
s3i = rt.array_length(&s3a)?;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
102 => {
s0i = 0i32;
l5i = s0i;
pc = 105; continue 'run;
}
105 => {
s0i = l5i;
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 131; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2i = l5i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l3a.clone();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "add", "(Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5i = l5i.wrapping_add(1i32);
pc = 105; continue 'run;
}
131 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 166; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l5a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
pc = 167; continue 'run;
}
166 => {
s0a = None;
pc = 167; continue 'run;
}
167 => {
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 15; continue 'run; }
pc = 172; continue 'run;
}
172 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c0::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/VarMap", "map", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "addAll", "([Ljava/lang/reflect/TypeVariable;[Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("io/leangen/geantyref/VarMap", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 21; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0i = 0i32;
l3i = s0i;
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l2a.clone();
s3i = l3i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 23; continue 'run;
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
s1a = l1a.clone();
s2a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "EXACT", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 29; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedTypeVariable"));
if s0i == 0 { pc = 267; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s0a)?.r();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 152; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l2a.clone();
s1a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "ALLOW_INCOMPLETE", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0i = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap$MappingMode", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 143; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedTypeVariable")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0i = 2i32;
s0a = rt.new_ref_array("[Ljava/lang/annotation/Annotation;", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l4a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m61, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/TypeVariableImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l6a.clone();
s4a = l5a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c27::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l7a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeVariableImpl")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s3a = l6a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c24::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
143 => {
s0a = rt.new_object("io/leangen/geantyref/UnresolvedTypeVariableException")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c8::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
152 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m17, descriptor: "(Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/TypeVariable;)Z", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "findFirst", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l4a = s0a.take();
s0i = 4i32;
s0a = rt.new_ref_array("[Ljava/lang/annotation/Annotation;", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l0a.clone();
s3a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s3a)?.r();
s4a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/reflect/AnnotatedType")?;
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = l4a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m61, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/VarMap", "map", "Ljava/util/Map;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
s1a = l5a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
267 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 494; continue 'run; }
pc = 274; continue 'run;
}
274 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 316; continue 'run;
}
316 => {
s0i = l7i;
s1a = l6a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 369; continue 'run; }
pc = 324; continue 'run;
}
324 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s2i = l7i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l8a = s0a.take();
s0a = l6a.clone();
s1i = l7i;
s2a = l8a.clone();
s3a = l5a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s3a.clone())])?.r();
s4i = l7i;
s3a = rt.array_load(&s3a, s4i)?.r();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l7i = l7i.wrapping_add(1i32);
pc = 316; continue 'run;
}
369 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m16, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
l7a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 413; continue 'run; }
pc = 409; continue 'run;
}
409 => {
s0a = None;
pc = 433; continue 'run;
}
413 => {
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s1a.clone())]))?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
pc = 433; continue 'run;
}
433 => {
l8a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Class")?;
s3a = l7a.clone();
s4a = l8a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l9a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l9a.clone();
s3i = 2i32;
s3a = rt.new_ref_array("[Ljava/lang/annotation/Annotation;", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = l3a.clone();
s6a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s6a.clone())])?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6a = l5a.clone();
s6a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s6a.clone())])?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m61, &[Value::R(s3a.clone())]))?.r();
s4a = l6a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
494 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 651; continue 'run; }
pc = 501; continue 'run;
}
501 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 543; continue 'run; }
pc = 537; continue 'run;
}
537 => {
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 562; continue 'run; }
pc = 543; continue 'run;
}
543 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 592; continue 'run;
}
562 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m15, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
l6a = s0a.take();
pc = 592; continue 'run;
}
592 => {
s0a = rt.new_object("io/leangen/geantyref/WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s3a = l5a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s3a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m14, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s3a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "[Ljava/lang/reflect/Type;")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c22::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l7a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedWildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l5a.clone();
s5a = l4a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c28::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
651 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 682; continue 'run; }
pc = 658; continue 'run;
}
658 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedArrayType")?;
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/AnnotatedArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
682 => {
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Not implemented: mapping "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "EXACT", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l4i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 35; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l3a.clone();
s1i = l4i;
s2a = l0a.clone();
s3a = l1a.clone();
s4i = l4i;
s3a = rt.array_load(&s3a, s4i)?.r();
s4a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l4i = l4i.wrapping_add(1i32);
pc = 9; continue 'run;
}
35 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m47, descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m13, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c0::m12, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("io/leangen/geantyref/VarMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("io/leangen/geantyref/VarMap", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/VarMap",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/ParameterizedType;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/reflect/TypeVariable;[Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "([Ljava/lang/reflect/TypeVariable;[Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "([Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "([Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "([Ljava/lang/reflect/Type;)[Ljava/lang/reflect/Type;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$5", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$4", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$3", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$2", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$1", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$map$0", descriptor: "(Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/TypeVariable;)Z", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "map", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/AnnotatedType;>;"), annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
