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
rt.put_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", &s0a, Value::R(s1a.clone()))?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 11; continue 'run;
}
11 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 42; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
36 => {
l4i = l4i.wrapping_add(1i32);
pc = 11; continue 'run;
}
42 => {
s0i = 0i32;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 49; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 43; continue 'run; }
pc = 40; continue 'run;
}
40 => {
pc = 49; continue 'run;
}
43 => {
l5i = l5i.wrapping_add(1i32);
pc = 14; continue 'run;
}
49 => {
s0a = l2a.clone();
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 19; continue 'run;
}
19 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 64; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 58; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 58; continue 'run;
}
58 => {
l4i = l4i.wrapping_add(1i32);
pc = 19; continue 'run;
}
64 => {
s0a = l1a.clone();
s1a = rt.get_static("org/spongepowered/configurate/util/Types$CombinedAnnotations", "EMPTY_ANNOTATION_ARRAY", "[Ljava/lang/annotation/Annotation;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 20; continue 'run;
}
20 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 67; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotationsByType", "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 61; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s1a = l7a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 61; continue 'run;
}
61 => {
l5i = l5i.wrapping_add(1i32);
pc = 20; continue 'run;
}
67 => {
s0a = l2a.clone();
s1a = rt.get_static("org/spongepowered/configurate/util/Types$CombinedAnnotations", "EMPTY_ANNOTATION_ARRAY", "[Ljava/lang/annotation/Annotation;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 49; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getDeclaredAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 43; continue 'run; }
pc = 40; continue 'run;
}
40 => {
pc = 49; continue 'run;
}
43 => {
l5i = l5i.wrapping_add(1i32);
pc = 14; continue 'run;
}
49 => {
s0a = l2a.clone();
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 20; continue 'run;
}
20 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 67; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getDeclaredAnnotationsByType", "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 61; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s1a = l7a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 61; continue 'run;
}
61 => {
l5i = l5i.wrapping_add(1i32);
pc = 20; continue 'run;
}
67 => {
s0a = l2a.clone();
s1a = rt.get_static("org/spongepowered/configurate/util/Types$CombinedAnnotations", "EMPTY_ANNOTATION_ARRAY", "[Ljava/lang/annotation/Annotation;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/util/Types$CombinedAnnotations", "elements", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 19; continue 'run;
}
19 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 64; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getDeclaredAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 58; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 58; continue 'run;
}
58 => {
l4i = l4i.wrapping_add(1i32);
pc = 19; continue 'run;
}
64 => {
s0a = l1a.clone();
s1a = rt.get_static("org/spongepowered/configurate/util/Types$CombinedAnnotations", "EMPTY_ANNOTATION_ARRAY", "[Ljava/lang/annotation/Annotation;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/annotation/Annotation;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/annotation/Annotation", s0i)?;
rt.put_static("org/spongepowered/configurate/util/Types$CombinedAnnotations", "EMPTY_ANNOTATION_ARRAY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/Types$CombinedAnnotations",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/AnnotatedElement"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/reflect/AnnotatedElement;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAnnotationPresent", descriptor: "(Ljava/lang/Class;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotation", descriptor: "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotations", descriptor: "()[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotationsByType", descriptor: "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredAnnotation", descriptor: "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredAnnotationsByType", descriptor: "(Ljava/lang/Class;)[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredAnnotations", descriptor: "()[Ljava/lang/annotation/Annotation;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ANNOTATION_ARRAY", descriptor: "[Ljava/lang/annotation/Annotation;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "elements", descriptor: "[Ljava/lang/reflect/AnnotatedElement;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
