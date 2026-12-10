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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s2a = rt.new_ref_array("java/lang/annotation/Annotation", s2i)?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c4::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/Type")?;
rt.put_field("io/leangen/geantyref/AnnotatedTypeImpl", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 35; continue 'run;
}
35 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 73; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", "Ljava/util/Map;", &s0a)?.r();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5i = l5i.wrapping_add(1i32);
pc = 35; continue 'run;
}
73 => {
return Ok(Value::Void);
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
s0a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/annotation/Annotation")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/annotation/Annotation", s1i)?;
s0a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/AnnotatedType"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/AnnotatedType")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0i = 1i32;
pc = 58; continue 'run;
}
57 => {
s0i = 0i32;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Static, "java/util/Arrays", "hashCode", "([Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/AnnotatedTypeImpl", "annotationsString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m44, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", "Ljava/util/Map;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = Some(rt.intern(""));
pc = 72; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/AnnotatedTypeImpl", "annotations", "Ljava/util/Map;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/Collection", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/annotation/Annotation", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(", "));
s2a = rt.invoke(Call::Static, "java/util/stream/Collectors", "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 72; continue 'run;
}
72 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Object", name: "toString", descriptor: "()Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", "));
s1a = rt.invoke(Call::Static, "java/util/stream/Collectors", "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/AnnotatedTypeImpl",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/AnnotatedType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;[Ljava/lang/annotation/Annotation;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotation", descriptor: "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotations", descriptor: "()[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredAnnotations", descriptor: "()[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "annotationsString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "typesString", descriptor: "([Ljava/lang/reflect/AnnotatedType;)Ljava/lang/String;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "type", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "annotations", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x4, signature: Some("Ljava/util/Map<Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;Ljava/lang/annotation/Annotation;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
