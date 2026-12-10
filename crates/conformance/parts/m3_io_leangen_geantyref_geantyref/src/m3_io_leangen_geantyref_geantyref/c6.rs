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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 69; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 57; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = Some(Obj::class("java/lang/Object"));
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
69 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 94; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c16::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
94 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 136; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 124; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l2a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
pc = 132; continue 'run;
}
124 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
pc = 132; continue 'run;
}
132 => {
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
136 => {
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("not supported: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "BOX_TYPES", "Ljava/util/Map;")?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
21 => {
s0a = l0a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "EXACT", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s2a.clone())]))?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
35 => {
s0a = rt.new_object("io/leangen/geantyref/VarMap")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c0::m0, &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l1a.clone();
l4a = s0a.take();
pc = 46; continue 'run;
}
46 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 137; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "addAll", "([Ljava/lang/reflect/TypeVariable;[Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_some() { pc = 127; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = None;
pc = 132; continue 'run;
}
127 => {
s0a = l8a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
pc = 132; continue 'run;
}
132 => {
l4a = s0a.take();
pc = 46; continue 'run;
}
137 => {
s0a = l3a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m58, &[Value::R(s1a.clone())]))?.r();
s2a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "EXACT", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m90, descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m89, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m53, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 165; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m88, descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m87, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m86, descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m85, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l4a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedWildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/WildcardType")?;
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l3a.clone();
s5a = l4a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c28::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
165 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedTypeVariable"));
if s0i == 0 { pc = 286; continue 'run; }
pc = 172; continue 'run;
}
172 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 218; continue 'run; }
pc = 194; continue 'run;
}
194 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 218; continue 'run; }
pc = 206; continue 'run;
}
206 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
218 => {
s0a = l2a.clone();
s1a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "ALLOW_INCOMPLETE", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0i = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap$MappingMode", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 230; continue 'run; }
pc = 228; continue 'run;
}
228 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
230 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Variable "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not declared by the given type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/Type", "getTypeName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" or its super types"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
286 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 332; continue 'run; }
pc = 293; continue 'run;
}
293 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l3a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m15, &[Value::R(s2a.clone())]))?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l3a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
332 => {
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
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i == 0 { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 1i32;
pc = 35; continue 'run;
}
34 => {
s0i = 0i32;
pc = 35; continue 'run;
}
35 => {
return Ok(Value::I(s0i));
}
36 => {
s0a = l1a.clone();
l2a = s0a.take();
pc = 38; continue 'run;
}
38 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 60; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i == 0 { pc = 52; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
52 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getEnclosingClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 38; continue 'run;
}
60 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
62 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 71; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
71 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unexpected type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i != 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i != 0 { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 53; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 43; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
43 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 53; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m25, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 64; continue 'run;
}
64 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 98; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 92; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
92 => {
l4i = l4i.wrapping_add(1i32);
pc = 64; continue 'run;
}
98 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s1a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = None;
pc = 23; continue 'run;
}
17 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 64; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "indexOf", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l4i = s0i;
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
64 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i != 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 340; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m42, &[Value::R(s0a.clone())]))?.r();
s1a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = None;
pc = 52; continue 'run;
}
46 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
pc = 52; continue 'run;
}
52 => {
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 61; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
61 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 70; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
70 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 80; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
80 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 147; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m22, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 113; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 113; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
113 => {
s0a = l4a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m22, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 139; continue 'run; }
pc = 126; continue 'run;
}
126 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 139; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
139 => {
s0a = l5a.clone();
s1a = l6a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
147 => {
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 169; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 169; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
169 => {
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 190; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 190; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
190 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l5a = s0a.take();
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 222; continue 'run; }
pc = 203; continue 'run;
}
203 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 222; continue 'run; }
pc = 214; continue 'run;
}
214 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
222 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 269; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0a = l7a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l8a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 269; continue 'run; }
pc = 261; continue 'run;
}
261 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
269 => {
s0i = 0i32;
l9i = s0i;
pc = 272; continue 'run;
}
272 => {
s0i = l9i;
s1a = l7a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 304; continue 'run; }
pc = 280; continue 'run;
}
280 => {
s0a = l7a.clone();
s1i = l9i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l8a.clone();
s2i = l9i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 298; continue 'run; }
pc = 296; continue 'run;
}
296 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
298 => {
l9i = l9i.wrapping_add(1i32);
pc = 272; continue 'run;
}
304 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 334; continue 'run; }
pc = 314; continue 'run;
}
314 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 338; continue 'run; }
pc = 334; continue 'run;
}
334 => {
s0i = 1i32;
pc = 339; continue 'run;
}
338 => {
s0i = 0i32;
pc = 339; continue 'run;
}
339 => {
return Ok(Value::I(s0i));
}
340 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/CaptureType"));
if s0i == 0 { pc = 404; continue 'run; }
pc = 347; continue 'run;
}
347 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 357; continue 'run; }
pc = 355; continue 'run;
}
355 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
357 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/CaptureType")?;
s0a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 373; continue 'run;
}
373 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 402; continue 'run; }
pc = 379; continue 'run;
}
379 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 396; continue 'run; }
pc = 394; continue 'run;
}
394 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
396 => {
l4i = l4i.wrapping_add(1i32);
pc = 373; continue 'run;
}
402 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
404 => {
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Type not supported: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedArrayType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m21, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = None;
pc = 22; continue 'run;
}
16 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 102; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 26; continue 'run;
}
26 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 56; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 50; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
50 => {
l5i = l5i.wrapping_add(1i32);
pc = 26; continue 'run;
}
56 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 70; continue 'run;
}
70 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 100; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l1a.clone();
s1a = l6a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 94; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
94 => {
l5i = l5i.wrapping_add(1i32);
pc = 70; continue 'run;
}
100 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
102 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i != 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 205; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 205; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
pc = 76; continue 'run;
}
51 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m26, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
76 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotatedInterfaces", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotatedSuperclass", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 119; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 119; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 119; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s4a = s3a.clone(); 
s5a = Some(Obj::class("java/lang/Object"));
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
119 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 136; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 157; continue 'run;
}
136 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l4a = s0a.take();
s0i = 1i32;
l5i = s0i;
s0a = l4a.clone();
s1i = 0i32;
s2a = l3a.clone();
s3a = l0a.clone();
s2a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m4, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 157; continue 'run;
}
157 => {
s0a = l2a.clone();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 168; continue 'run;
}
168 => {
s0i = l8i;
s1i = l7i;
if s0i >= s1i { pc = 202; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0a = l6a.clone();
s1i = l8i;
s0a = rt.array_load(&s0a, s1i)?.r();
l9a = s0a.take();
s0a = l4a.clone();
s1i = l5i;
l5i = l5i.wrapping_add(1i32);
s2a = l9a.clone();
s3a = l0a.clone();
s2a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m4, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l8i = l8i.wrapping_add(1i32);
pc = 168; continue 'run;
}
202 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
205 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedTypeVariable"));
if s0i == 0 { pc = 224; continue 'run; }
pc = 212; continue 'run;
}
212 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedTypeVariable")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
224 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 241; continue 'run; }
pc = 231; continue 'run;
}
231 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
241 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/AnnotatedCaptureTypeImpl"));
if s0i == 0 { pc = 256; continue 'run; }
pc = 248; continue 'run;
}
248 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedCaptureTypeImpl", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
256 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 268; continue 'run; }
pc = 263; continue 'run;
}
263 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m26, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
268 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 280; continue 'run; }
pc = 272; continue 'run;
}
272 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
280 => {
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("not implemented type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m21, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 46; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 46; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
l3i = s0i;
s0i = 3i32;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l2a = s0a.take();
pc = 90; continue 'run;
}
46 => {
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m25, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 3i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 63; continue 'run;
}
63 => {
s0i = l3i;
s1a = l4a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 90; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l2a.clone();
s1i = l3i;
s2a = l4a.clone();
s3i = l3i;
s2a = rt.array_load(&s2a, s3i)?.r();
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/annotation/Annotation", s3i)?;
s2a = rt.init("io/leangen/geantyref/AnnotatedArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l3i = l3i.wrapping_add(1i32);
pc = 63; continue 'run;
}
90 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s3a = s2a.clone(); 
s4a = Some(Obj::class("java/lang/Object"));
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s3a = s2a.clone(); 
s4a = Some(Obj::class("java/lang/Cloneable"));
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s3a = s2a.clone(); 
s4a = Some(Obj::class("java/io/Serializable"));
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = rt.get_static("io/leangen/geantyref/VarMap$MappingMode", "ALLOW_INCOMPLETE", "Lio/leangen/geantyref/VarMap$MappingMode;")?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotatedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m42, &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 59; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("The field "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not a member of type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
59 => {
s0a = l3a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m43, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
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
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("io/leangen/geantyref/VarMap")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c0::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l6a = s0a.take();
s0i = rt.get_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 79; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l5a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 79; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
79 => {
s0i = 0i32;
l7i = s0i;
pc = 82; continue 'run;
}
82 => {
s0i = l7i;
s1a = l4a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 168; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l4a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 144; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
s1a = s0a.clone(); 
s2a = l8a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s3a = rt.new_object("io/leangen/geantyref/AnnotatedTypeVariableImpl")?;
s4a = s3a.clone(); 
s5a = l5a.clone();
s6i = l7i;
s5a = rt.array_load(&s5a, s6i)?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c24::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l9a = s0a.take();
s0a = l9a.clone();
l8a = s0a.take();
s0a = l2a.clone();
s1a = l9a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 144; continue 'run;
}
144 => {
s0a = l6a.clone();
s1i = l7i;
s2a = l8a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l1a.clone();
s1a = l5a.clone();
s2i = l7i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l8a.clone();
rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "add", "(Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l7i = l7i.wrapping_add(1i32);
pc = 82; continue 'run;
}
168 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 176; continue 'run;
}
176 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 207; continue 'run; }
pc = 186; continue 'run;
}
186 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
l8a = s0a.take();
s0a = l8a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedCaptureTypeImpl", "init", "(Lio/leangen/geantyref/VarMap;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 176; continue 'run;
}
207 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 232; continue 'run; }
pc = 228; continue 'run;
}
228 => {
s0a = None;
pc = 245; continue 'run;
}
232 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m42, &[Value::R(s0a.clone())]))?.r();
pc = 245; continue 'run;
}
245 => {
l8a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m82, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
l9a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l9a.clone();
s4a = l8a.clone();
if s4a.is_some() { pc = 293; continue 'run; }
pc = 289; continue 'run;
}
289 => {
s4a = None;
pc = 300; continue 'run;
}
293 => {
s4a = l8a.clone();
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())])?.r();
pc = 300; continue 'run;
}
300 => {
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l10a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l10a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l6a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 52; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 47; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m44, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("[]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 51; continue 'run;
}
47 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 51; continue 'run;
}
51 => {
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s3a.clone())])?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m46, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 100; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 27; continue 'run;
}
27 => {
s0i = l5i;
s1a = l4a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 82; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
l6a = s0a.take();
s0a = l4a.clone();
s1i = l5i;
s2a = l6a.clone();
s3a = l0a.clone();
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s3a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s3a.clone())])?.r();
s4i = l5i;
s3a = rt.array_load(&s3a, s4i)?.r();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m51, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l5i = l5i.wrapping_add(1i32);
pc = 27; continue 'run;
}
82 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l0a.clone();
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s3a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l4a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
100 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/CaptureType"));
if s0i == 0 { pc = 254; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$CaptureCacheKey")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "io/leangen/geantyref/CaptureType")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c12::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 140; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
return Ok(Value::R(s0a.clone()));
}
140 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/CaptureType")?;
l4a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l4a.clone();
s3a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getWildcardType", "()Ljava/lang/reflect/WildcardType;", &[Value::R(s3a.clone())])?.r();
s4i = l1i;
s5a = l2a.clone();
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone())]))?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s4a = l4a.clone();
s4a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getTypeVariable", "()Ljava/lang/reflect/TypeVariable;", &[Value::R(s4a.clone())])?.r();
s5i = l1i;
s6a = l2a.clone();
s4a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s4a.clone()), Value::I(s5i), Value::R(s6a.clone())]))?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/AnnotatedTypeVariable")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$CaptureCacheKey")?;
s2a = s1a.clone(); 
s3a = l4a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c12::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m81, descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::I(s1i), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m80, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l6a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "setAnnotatedUpperBounds", "([Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
254 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 358; continue 'run; }
pc = 261; continue 'run;
}
261 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m79, descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::I(s1i), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m78, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s2a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m77, descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![Value::I(s1i), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m76, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l5a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedWildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l0a.clone();
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s3a.clone())]))?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l4a.clone();
s5a = l5a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c28::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
358 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 377; continue 'run; }
pc = 365; continue 'run;
}
365 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeVariableImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/TypeVariable")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
377 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 413; continue 'run; }
pc = 384; continue 'run;
}
384 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l3a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/annotation/Annotation", s3i)?;
s4a = l3a.clone();
s4a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())])?.r();
s5i = l1i;
s6a = l2a.clone();
s4a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s4a.clone()), Value::I(s5i), Value::R(s6a.clone())]))?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
413 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 490; continue 'run; }
pc = 420; continue 'run;
}
420 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 460; continue 'run; }
pc = 432; continue 'run;
}
432 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l4a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/annotation/Annotation", s1i)?;
s0a = rt.init("io/leangen/geantyref/AnnotatedArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
460 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 477; continue 'run; }
pc = 468; continue 'run;
}
468 => {
s0i = l1i;
if s0i == 0 { pc = 477; continue 'run; }
pc = 472; continue 'run;
}
472 => {
s0a = l3a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m60, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
477 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
490 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unrecognized type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/Type", "getTypeName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/ParameterizedType")?;
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/AnnotatedCaptureType"));
if s0i == 0 { pc = 82; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/AnnotatedCaptureType")?;
l2a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "io/leangen/geantyref/CaptureType")?;
s3a = l2a.clone();
s3a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedWildcardType", "()Ljava/lang/reflect/AnnotatedWildcardType;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
s4a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedTypeVariable", "()Ljava/lang/reflect/AnnotatedTypeVariable;", &[Value::R(s4a.clone())])?.r();
s5a = l2a.clone();
s5a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s5a.clone())])?.r();
s6a = l1a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
82 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 125; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedWildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/WildcardType")?;
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s4a.clone())])?.r();
s5a = l0a.clone();
s5a = rt.check_cast(s5a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s5a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c28::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
125 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedTypeVariable"));
if s0i == 0 { pc = 150; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeVariableImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/TypeVariable")?;
s3a = l1a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c24::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
150 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 181; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/AnnotatedArrayType")?;
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
181 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
if s0i == 0 { pc = 22; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
24 => {
s0a = l0a.clone();
s1i = 2i32;
s1a = rt.new_ref_array("[Ljava/lang/annotation/Annotation;", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s4a.clone())])?.r();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4a = l1a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m61, &[Value::R(s1a.clone())]))?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m50, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/annotation/Annotation", s1i)?;
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m75, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s1a.clone())]))?.r();
s2a = l3a.clone();
s0a = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l5a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3i = 2i32;
s3a = rt.new_ref_array("[Ljava/lang/annotation/Annotation;", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = l0a.clone();
s6a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s6a.clone())])?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6a = l1a.clone();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m61, &[Value::R(s3a.clone())]))?.r();
s4a = l2a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m57, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$1")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c26::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$2")?;
s2a = s1a.clone(); 
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c7::m0, &[Value::R(s2a.clone())])?;
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedParameterizedType"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedParameterizedType")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitParameterizedType", "(Ljava/lang/reflect/AnnotatedParameterizedType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedWildcardType"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitWildcardType", "(Ljava/lang/reflect/AnnotatedWildcardType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedTypeVariable"));
if s0i == 0 { pc = 48; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedTypeVariable")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitVariable", "(Ljava/lang/reflect/AnnotatedTypeVariable;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
48 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 64; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/AnnotatedArrayType")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitArray", "(Ljava/lang/reflect/AnnotatedArrayType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
64 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/AnnotatedCaptureType"));
if s0i == 0 { pc = 80; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "io/leangen/geantyref/AnnotatedCaptureType")?;
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitCaptureType", "(Lio/leangen/geantyref/AnnotatedCaptureType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
80 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 98; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitClass", "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
98 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeVisitor", "visitUnmatched", "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("io/leangen/geantyref/ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m47, descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m74, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l2a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c10::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BinaryOperator", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m72, descriptor: "([Ljava/lang/annotation/Annotation;[Ljava/lang/annotation/Annotation;)[Ljava/lang/annotation/Annotation;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "reduce", "(Ljava/util/function/BinaryOperator;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/annotation/Annotation", s1i)?;
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
19 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 28; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
28 => {
s0i = 0i32;
l2i = s0i;
pc = 30; continue 'run;
}
30 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 88; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 80; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 82; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
82 => {
l2i = l2i.wrapping_add(1i32);
pc = 30; continue 'run;
}
88 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m71, descriptor: "(Ljava/lang/reflect/AnnotatedType;)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "mapToInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 0i32;
s2a = rt.make_lambda("java/util/function/IntBinaryOperator", "applyAsInt", "(II)I", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m70, descriptor: "(II)I", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "java/util/stream/IntStream", "reduce", "(ILjava/util/function/IntBinaryOperator;)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
l1i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m69, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/util/stream/Stream;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "flatMap", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m64, &[Value::R(s0a.clone())]))?.i();
l2i = s0i;
s0i = 31i32;
s1i = l1i;
s0i = s0i.wrapping_mul(s1i);
s1i = l2i;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m68, descriptor: "(Ljava/lang/annotation/Annotation;)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "mapToInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 0i32;
s2a = rt.make_lambda("java/util/function/IntBinaryOperator", "applyAsInt", "(II)I", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m67, descriptor: "(II)I", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "java/util/stream/IntStream", "reduce", "(ILjava/util/function/IntBinaryOperator;)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m65(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/AnnotatedTypeImpl"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
pc = 25; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m55, &[Value::R(s0a.clone())]))?.r();
pc = 25; continue 'run;
}
25 => {
l0a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/AnnotatedTypeImpl"));
if s0i == 0 { pc = 37; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
pc = 41; continue 'run;
}
37 => {
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m55, &[Value::R(s0a.clone())]))?.r();
pc = 41; continue 'run;
}
41 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 127i32;
s1i = l0i;
s0i = s0i.wrapping_mul(s1i);
s1i = l1i;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m68(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 31i32;
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m70(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 127i32;
s1i = l0i;
s0i = s0i.wrapping_mul(s1i);
s1i = l1i;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m71(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m72(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/stream/Stream", "concat", "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "distinct", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c6::m73, descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.new_ref_array("java/lang/annotation/Annotation", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m75(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m76(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m77(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l0i;
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m79(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l0i;
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m80(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m81(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l0i;
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m82(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m85(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m86(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m87(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m88(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m89(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m90(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m91(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m54, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m92(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m60, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m93(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("io/leangen/geantyref/GenericTypeReflector"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 1i32;
pc = 14; continue 'run;
}
13 => {
s0i = 0i32;
pc = 14; continue 'run;
}
14 => {
rt.put_static("io/leangen/geantyref/GenericTypeReflector", "$assertionsDisabled", Value::I(s0i))?;
s0a = rt.new_object("io/leangen/geantyref/WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/reflect/Type", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/reflect/Type", s3i)?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c22::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("io/leangen/geantyref/GenericTypeReflector", "UNBOUND_WILDCARD", Value::R(s0a.clone()))?;
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Boolean"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Byte"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Character"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Double"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Float"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Integer"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Long"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Short"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Void"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
rt.put_static("io/leangen/geantyref/GenericTypeReflector", "BOX_TYPES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/GenericTypeReflector",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "erase", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Class;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Ljava/lang/Class<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "box", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isFullyBound", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapTypeParameters", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapTypeParameters", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveExactType", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveExactType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveType", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveType", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isMissingTypeParameters", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addWildcardParameters", descriptor: "(Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getExactSuperType", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/Class;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/AnnotatedType;Ljava/lang/Class<*>;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "getExactSuperType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getExactSubType", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/Class;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/AnnotatedType;Ljava/lang/Class<*>;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "getExactSubType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getTypeParameter", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/TypeVariable;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/TypeVariable<+Ljava/lang/Class<*>;>;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "getTypeParameter", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/TypeVariable;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/reflect/TypeVariable<+Ljava/lang/Class<*>;>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "isSuperType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isArraySupertype", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getArrayComponentType", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getArrayComponentType", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "extractVariables", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;Ljava/lang/reflect/AnnotatedParameterizedType;Ljava/lang/Class;Lio/leangen/geantyref/VarMap;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/AnnotatedParameterizedType;Ljava/lang/reflect/AnnotatedParameterizedType;Ljava/lang/Class<*>;Lio/leangen/geantyref/VarMap;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getExactDirectSuperTypes", descriptor: "(Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getArrayExactDirectSuperTypes", descriptor: "(Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactReturnType", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactReturnType", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getReturnType", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getReturnType", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getReturnType", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactFieldType", descriptor: "(Ljava/lang/reflect/Field;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactFieldType", descriptor: "(Ljava/lang/reflect/Field;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFieldType", descriptor: "(Ljava/lang/reflect/Field;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFieldType", descriptor: "(Ljava/lang/reflect/Field;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFieldType", descriptor: "(Ljava/lang/reflect/Field;Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactParameterTypes", descriptor: "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getExactParameterTypes", descriptor: "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/Type;)[Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getParameterTypes", descriptor: "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getParameterTypes", descriptor: "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/Type;)[Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getParameterTypes", descriptor: "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "capture", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "capture", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTypeName", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/String;", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUpperBoundClassAndInterfaces", descriptor: "(Ljava/lang/reflect/Type;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Ljava/util/List<Ljava/lang/Class<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "annotate", descriptor: "(Ljava/lang/reflect/Type;Z)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "annotate", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "annotate", descriptor: "(Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "annotate", descriptor: "(Ljava/lang/reflect/Type;ZLjava/util/Map;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;ZLjava/util/Map<Lio/leangen/geantyref/GenericTypeReflector$CaptureCacheKey;Ljava/lang/reflect/AnnotatedType;>;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceAnnotations", descriptor: "(Ljava/lang/reflect/AnnotatedType;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;[Ljava/lang/annotation/Annotation;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "updateAnnotations", descriptor: "(Ljava/lang/reflect/AnnotatedType;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;[Ljava/lang/annotation/Annotation;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeAnnotations", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceParameters", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceParameters", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCanonical", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toCanonicalBoxed", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toCanonical", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Function;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T::Ljava/lang/reflect/AnnotatedType;>(TT;Ljava/util/function/Function<Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "expandGenerics", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/TypeVisitor;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "expandClassGenerics", descriptor: "(Ljava/lang/Class;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;)Ljava/lang/reflect/AnnotatedParameterizedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "merge", descriptor: "([[Ljava/lang/annotation/Annotation;)[Ljava/lang/annotation/Annotation;", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "typeArraysEqual", descriptor: "([Ljava/lang/reflect/AnnotatedType;[Ljava/lang/reflect/AnnotatedType;)Z", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "([Ljava/lang/reflect/AnnotatedType;)I", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "(Ljava/util/stream/Stream;)I", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/stream/Stream<Ljava/lang/annotation/Annotation;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedType;)Z", is_static: true, code: Some(m65 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "buildUpperBoundClassAndInterfaces", descriptor: "(Ljava/lang/reflect/Type;Ljava/util/Set;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/util/Set<Ljava/lang/Class<*>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hashCode$23", descriptor: "(II)I", is_static: true, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hashCode$22", descriptor: "(Ljava/lang/annotation/Annotation;)I", is_static: true, code: Some(m68 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hashCode$21", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/util/stream/Stream;", is_static: true, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hashCode$20", descriptor: "(II)I", is_static: true, code: Some(m70 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hashCode$19", descriptor: "(Ljava/lang/reflect/AnnotatedType;)I", is_static: true, code: Some(m71 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$merge$18", descriptor: "([Ljava/lang/annotation/Annotation;[Ljava/lang/annotation/Annotation;)[Ljava/lang/annotation/Annotation;", is_static: true, code: Some(m72 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$null$17", descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$expandClassGenerics$16", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$replaceParameters$15", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m75 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$14", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m76 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$13", descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m77 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$12", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$11", descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m79 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$10", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m80 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$annotate$9", descriptor: "(ZLjava/util/Map;Ljava/lang/reflect/Type;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m81 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$capture$8", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m82 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getParameterTypes$7", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getExactParameterTypes$6", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$5", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m85 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$4", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m86 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$3", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m87 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$2", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m88 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$1", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m89 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$resolveType$0", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lio/leangen/geantyref/VarMap$MappingMode;Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m90 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m91 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Ljava/lang/Class;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: Some(m92 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m93 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNBOUND_WILDCARD", descriptor: "Ljava/lang/reflect/WildcardType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BOX_TYPES", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Map<Ljava/lang/Class<*>;Ljava/lang/Class<*>;>;"), annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
