#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("io/leangen/geantyref/CaptureTypeImpl")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/reflect/WildcardType")?;
s4a = l2a.clone();
s4a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/reflect/TypeVariable")?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c5::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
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
s3a = l3a.clone();
s4a = None;
s5a = None;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c30::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::Void);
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s1a = l1a.clone();
s2a = l5a.clone();
if s2a.is_none() { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s2a = l5a.clone();
pc = 46; continue 'run;
}
12 => {
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/stream/Stream", "concat", "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c30::m12, descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true }, vec![]);
s2a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "[Ljava/lang/annotation/Annotation;")?;
pc = 46; continue 'run;
}
46 => {
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "wildcard", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "variable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedLowerBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "lowerBounds", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/stream/Stream", "concat", "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c30::m11, descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/annotation/Annotation;")?;
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "declaredAnnotations", &s0a, Value::R(s1a.clone()))?;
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
let mut l3a: Ref = None;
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "variable", "Ljava/lang/reflect/AnnotatedTypeVariable;", &s3a)?.r();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedTypeVariable", "getAnnotatedBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/AnnotatedType;)[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "wildcard", "Ljava/lang/reflect/AnnotatedWildcardType;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedWildcardType", "getAnnotatedUpperBounds", "()[Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 87; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = Some(Obj::class("java/lang/Object"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 87; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l2a.clone();
s1a = l3a.clone();
s2i = 1i32;
s3a = l3a.clone();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s1a = rt.invoke(Call::Interface, "java/util/List", "subList", "(II)Ljava/util/List;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 93; continue 'run;
}
87 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 93; continue 'run;
}
93 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s1a = rt.new_ref_array("java/lang/reflect/AnnotatedType", s1i)?;
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "type", "Lio/leangen/geantyref/CaptureType;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/CaptureTypeImpl")?;
s1a = l1a.clone();
rt.invoke(Call::Virtual, "io/leangen/geantyref/CaptureTypeImpl", "init", "(Lio/leangen/geantyref/VarMap;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "declaredAnnotations", "[Ljava/lang/annotation/Annotation;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/AnnotatedType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "upperBounds", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "type", "Lio/leangen/geantyref/CaptureType;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/reflect/AnnotatedType", name: "getType", descriptor: "()Ljava/lang/reflect/Type;" }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m3_io_leangen_geantyref_geantyref::c30::m10, descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toArray", "(Ljava/util/function/IntFunction;)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/reflect/Type;")?;
rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "setUpperBounds", "([Ljava/lang/reflect/Type;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "lowerBounds", "[Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/AnnotatedType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/AnnotatedType;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "variable", "Ljava/lang/reflect/AnnotatedTypeVariable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "wildcard", "Ljava/lang/reflect/AnnotatedWildcardType;", &s0a)?.r();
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
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_ref_array("java/lang/annotation/Annotation", s0i)?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("io/leangen/geantyref/AnnotatedCaptureTypeImpl"));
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
rt.put_static("io/leangen/geantyref/AnnotatedCaptureTypeImpl", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/AnnotatedCaptureTypeImpl",
    super_name: "io/leangen/geantyref/AnnotatedTypeImpl",
    interfaces: &["io/leangen/geantyref/AnnotatedCaptureType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/AnnotatedWildcardType;Ljava/lang/reflect/AnnotatedTypeVariable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lio/leangen/geantyref/CaptureType;Ljava/lang/reflect/AnnotatedWildcardType;Ljava/lang/reflect/AnnotatedTypeVariable;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lio/leangen/geantyref/CaptureType;Ljava/lang/reflect/AnnotatedWildcardType;Ljava/lang/reflect/AnnotatedTypeVariable;[Ljava/lang/reflect/AnnotatedType;[Ljava/lang/annotation/Annotation;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "init", descriptor: "(Lio/leangen/geantyref/VarMap;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredAnnotations", descriptor: "()[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedUpperBounds", descriptor: "()[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAnnotatedUpperBounds", descriptor: "([Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedLowerBounds", descriptor: "()[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedTypeVariable", descriptor: "()Ljava/lang/reflect/AnnotatedTypeVariable;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedWildcardType", descriptor: "()Ljava/lang/reflect/AnnotatedWildcardType;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$setAnnotatedUpperBounds$2", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$1", descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(I)[Ljava/lang/annotation/Annotation;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "wildcard", descriptor: "Ljava/lang/reflect/AnnotatedWildcardType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "variable", descriptor: "Ljava/lang/reflect/AnnotatedTypeVariable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "lowerBounds", descriptor: "[Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "upperBounds", descriptor: "[Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "type", descriptor: "Lio/leangen/geantyref/CaptureType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "declaredAnnotations", descriptor: "[Ljava/lang/annotation/Annotation;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
