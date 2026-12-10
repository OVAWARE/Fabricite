#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
15 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 35; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m1, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
35 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
return Ok(Value::I(s0i));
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/util/Types", "BOXED_TO_PRIMITIVE", "Ljava/util/Map;")?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/Type")?;
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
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
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.get_static("java/lang/Boolean", "FALSE", "Ljava/lang/Boolean;")?.r();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 46; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
46 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 58; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
58 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 70; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
70 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 82; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
82 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 94; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0j = 0i64;
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
94 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 106; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0f = f32::from_bits(0x0);
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
106 => {
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 118; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0d = f64::from_bits(0x0);
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
118 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "get", "(Ljava/lang/Object;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/util/Types", "PRIMITIVE_TO_BOXED", "Ljava/util/Map;")?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/Type")?;
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/util/Types$CombinedAnnotations")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3i = rt.array_length(&s3a)?;
s2a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "[Ljava/lang/reflect/AnnotatedElement;")?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c196::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Provided type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is a raw type, which is not accepted."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
39 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Boolean"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Character"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Byte"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Short"));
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
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Float"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Double"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Void"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(Obj::class("java/lang/Boolean"));
s2a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Character"));
s2a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Byte"));
s2a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Short"));
s2a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Integer"));
s2a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Long"));
s2a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Float"));
s2a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Double"));
s2a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Void"));
s2a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c198::m13, descriptor: "(Ljava/util/Map;)V", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m6, &[Value::R(s0a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/util/Types", "BOXED_TO_PRIMITIVE", Value::R(s0a.clone()))?;
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c198::m12, descriptor: "(Ljava/util/Map;)V", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m6, &[Value::R(s0a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/util/Types", "PRIMITIVE_TO_BOXED", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/Types",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isArray", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isBoxedPrimitive", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unbox", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultValue", descriptor: "(Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "box", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeListType", descriptor: "(Lio/leangen/geantyref/TypeToken;)Lio/leangen/geantyref/TypeToken;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TT;>;)Lio/leangen/geantyref/TypeToken<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combinedAnnotations", descriptor: "([Ljava/lang/reflect/AnnotatedElement;)Ljava/lang/reflect/AnnotatedElement;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "requireCompleteParameters", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "allSuperTypes", descriptor: "(Ljava/lang/reflect/Type;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Ljava/util/stream/Stream<Ljava/lang/reflect/Type;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "allSuperTypesAndInterfaces", descriptor: "(Ljava/lang/reflect/Type;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Ljava/util/stream/Stream<Ljava/lang/reflect/Type;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "calculateSuperTypes", descriptor: "(Ljava/lang/reflect/Type;Z)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Z)Ljava/util/stream/Stream<Ljava/lang/reflect/Type;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/util/Map;)V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/util/Map;)V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BOXED_TO_PRIMITIVE", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;>;"), annotations: &[] } }, FieldInfo { name: "PRIMITIVE_TO_BOXED", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
