#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("io/leangen/geantyref/AnnotatedArrayTypeImpl", "componentType", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("io/leangen/geantyref/AnnotatedArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("io/leangen/geantyref/GenericArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c16::m2, &[Value::R(s2a.clone())]))?.r();
s3a = l1a.clone();
s4a = l0a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
s0a = rt.get_field("io/leangen/geantyref/AnnotatedArrayTypeImpl", "componentType", "Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedArrayType"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedArrayType", "getAnnotatedGenericComponentType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedArrayTypeImpl", "componentType", "Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 1i32;
pc = 39; continue 'run;
}
38 => {
s0i = 0i32;
pc = 39; continue 'run;
}
39 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m7, &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedArrayTypeImpl", "componentType", "Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedArrayTypeImpl", "componentType", "Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedArrayTypeImpl", "annotationsString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("[]"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/AnnotatedArrayTypeImpl",
    super_name: "io/leangen/geantyref/AnnotatedTypeImpl",
    interfaces: &["java/lang/reflect/AnnotatedArrayType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createArrayType", descriptor: "(Ljava/lang/reflect/AnnotatedType;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedArrayType;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedGenericComponentType", descriptor: "()Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "componentType", descriptor: "Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
