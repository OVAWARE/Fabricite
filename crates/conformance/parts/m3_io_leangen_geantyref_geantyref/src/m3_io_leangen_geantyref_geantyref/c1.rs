#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "io/leangen/geantyref/CaptureType")?;
rt.put_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "raw", &s0a, Value::R(s1a.clone()))?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 127i32;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "raw", "Lio/leangen/geantyref/CaptureType;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getWildcardType", "()Ljava/lang/reflect/WildcardType;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "raw", "Lio/leangen/geantyref/CaptureType;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "io/leangen/geantyref/CaptureType", "getTypeVariable", "()Ljava/lang/reflect/TypeVariable;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", "Lio/leangen/geantyref/AnnotatedCaptureType;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s1i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m64, &[Value::R(s1a.clone())]))?.i();
s0i = s0i ^ s1i;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", "Lio/leangen/geantyref/AnnotatedCaptureType;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", "Lio/leangen/geantyref/AnnotatedCaptureType;", &s1a)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 84; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$CaptureCacheKey")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "raw", "Lio/leangen/geantyref/CaptureType;", &s2a)?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c12::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = rt.new_object("io/leangen/geantyref/GenericTypeReflector$CaptureCacheKey")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
s3a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "raw", "Lio/leangen/geantyref/CaptureType;", &s3a)?.r();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c12::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "io/leangen/geantyref/GenericTypeReflector$CaptureCacheKey", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 88; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", "Lio/leangen/geantyref/AnnotatedCaptureType;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.get_field("io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey", "capture", "Lio/leangen/geantyref/AnnotatedCaptureType;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "io/leangen/geantyref/AnnotatedCaptureType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 88; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0i = 1i32;
pc = 89; continue 'run;
}
88 => {
s0i = 0i32;
pc = 89; continue 'run;
}
89 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/TypeVisitor$AnnotatedCaptureCacheKey",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lio/leangen/geantyref/AnnotatedCaptureType;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "capture", descriptor: "Lio/leangen/geantyref/AnnotatedCaptureType;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "raw", descriptor: "Lio/leangen/geantyref/CaptureType;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
