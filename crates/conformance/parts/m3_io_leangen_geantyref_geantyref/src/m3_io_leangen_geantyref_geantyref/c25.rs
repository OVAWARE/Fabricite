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
s1a = rt.new_object("java/util/IdentityHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/IdentityHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/TypeVisitor", "varCache", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/TypeVisitor", "captureCache", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedParameterizedType", "getAnnotatedActualTypeArguments", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m19, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m18, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m53, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m17, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m16, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m15, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m14, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l3a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2i = rt.array_length(&s2a)?;
if s2i <= 0 { pc = 107; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s2a = l3a.clone();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s2a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s2a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m13, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s2a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "[Ljava/lang/reflect/Type;")?;
pc = 116; continue 'run;
}
107 => {
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/reflect/Type", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
pc = 116; continue 'run;
}
116 => {
s3a = l2a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s3a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m12, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s3a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "[Ljava/lang/reflect/Type;")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c22::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedWildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
s5a = l3a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c28::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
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
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "varCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "varCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedTypeVariableImpl")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c24::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "varCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m11, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m10, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeVariableImpl", "init", "([Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/AnnotatedArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/GenericArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c16::m2, &[Value::R(s2a.clone())]))?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c1::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "captureCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "captureCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedCaptureTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "io/leangen/geantyref/CaptureType")?;
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedWildcardType", "()Ljava/lang/reflect/AnnotatedWildcardType;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s3a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/reflect/AnnotatedWildcardType")?;
s4a = l1a.clone();
s4a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedTypeVariable", "()Ljava/lang/reflect/AnnotatedTypeVariable;", &[Value::R(s4a.clone())])?.r();
s5a = l0a.clone();
s4a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s4a.clone()), Value::R(s5a.clone())]))?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/AnnotatedTypeVariable")?;
s5a = None;
s6a = l1a.clone();
s6a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s6a.clone())])?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor", "captureCache", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m9, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c25::m8, descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "setAnnotatedUpperBounds", "([Ljava/lang/reflect/AnnotatedType;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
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
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s0a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s0i)?;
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m59, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/TypeVisitor",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitParameterizedType", descriptor: "(Ljava/lang/reflect/AnnotatedParameterizedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitWildcardType", descriptor: "(Ljava/lang/reflect/AnnotatedWildcardType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitVariable", descriptor: "(Ljava/lang/reflect/AnnotatedTypeVariable;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitArray", descriptor: "(Ljava/lang/reflect/AnnotatedArrayType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitCaptureType", descriptor: "(Lio/leangen/geantyref/AnnotatedCaptureType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitClass", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitUnmatched", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitCaptureType$11", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitCaptureType$10", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitVariable$9", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitVariable$8", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$7", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$6", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$5", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$4", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$3", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitWildcardType$2", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitParameterizedType$1", descriptor: "(I)[Ljava/lang/reflect/AnnotatedType;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$visitParameterizedType$0", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "varCache", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/reflect/TypeVariable;Ljava/lang/reflect/AnnotatedTypeVariable;>;"), annotations: &[] } }, FieldInfo { name: "captureCache", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Lio/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey;Ljava/lang/reflect/AnnotatedType;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
