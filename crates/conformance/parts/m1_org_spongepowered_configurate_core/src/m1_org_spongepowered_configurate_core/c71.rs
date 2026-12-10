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
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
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
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_IS_RECORD", "Ljava/lang/invoke/MethodHandle;")?.r();
if s0a.is_none() { pc = 267; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_GET_RECORD_COMPONENTS", "Ljava/lang/invoke/MethodHandle;")?.r();
if s0a.is_none() { pc = 267; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ANNOTATED_TYPE", "Ljava/lang/invoke/MethodHandle;")?.r();
if s0a.is_none() { pc = 267; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_NAME", "Ljava/lang/invoke/MethodHandle;")?.r();
if s0a.is_none() { pc = 267; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ACCESSOR", "Ljava/lang/invoke/MethodHandle;")?.r();
if s0a.is_none() { pc = 267; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_IS_RECORD", "Ljava/lang/invoke/MethodHandle;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l3a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandle", "invoke", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 257; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_GET_RECORD_COMPONENTS", "Ljava/lang/invoke/MethodHandle;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandle", "invoke", "(Ljava/lang/Class;)[Ljava/lang/reflect/AnnotatedElement;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_ref_array("java/lang/Class", s0i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
s0a = l4a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l7i = s0i;
pc = 75; continue 'run;
}
75 => {
s0i = l6i;
s1i = l7i;
if s0i >= s1i { pc = 227; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l4a.clone();
s1i = l6i;
s0a = match rt.array_load(&s0a, s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l8a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ACCESSOR", "Ljava/lang/invoke/MethodHandle;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandle", "invoke", "(Ljava/lang/reflect/AnnotatedElement;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l9a = s0a.take();
s0a = l9a.clone();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_NAME", "Ljava/lang/invoke/MethodHandle;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandle", "invoke", "(Ljava/lang/reflect/AnnotatedElement;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l10a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ANNOTATED_TYPE", "Ljava/lang/invoke/MethodHandle;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandle", "invoke", "(Ljava/lang/reflect/AnnotatedElement;)Ljava/lang/reflect/AnnotatedType;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l11a = s0a.take();
s0a = l5a.clone();
s1i = l6i;
s2a = l11a.clone();
s2a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s0a, s1i, Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l3a.clone();
s1a = l10a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l12a = s0a.take();
s0a = l12a.clone();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l11a.clone();
s1a = l1a.clone();
s0a = match rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l13a = s0a.take();
s0i = 3i32;
s0a = match rt.new_ref_array("java/lang/reflect/AnnotatedElement", s0i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l8a.clone();
match rt.array_store(&s1a, s2i, Value::R(s3a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l12a.clone();
match rt.array_store(&s1a, s2i, Value::R(s3a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l9a.clone();
match rt.array_store(&s1a, s2i, Value::R(s3a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m7, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l14a = s0a.take();
s0i = l6i;
l15i = s0i;
s0a = l2a.clone();
s1a = l10a.clone();
s2a = l13a.clone();
s3a = l14a.clone();
s4i = l15i;
s4a = rt.make_lambda("org/spongepowered/configurate/objectmapping/FieldData$Deserializer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/Supplier;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c71::m3, descriptor: "(I[Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/Supplier;)V", is_static: true }, vec![Value::I(s4i)]);
s5a = l9a.clone();
s6a = s5a.clone(); 
s6a = match rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s5a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c71::m2, descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s5a.clone())]);
match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector", "accept", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l6i = l6i.wrapping_add(1i32);
pc = 75; continue 'run;
}
227 => {
s0a = l3a.clone();
s1a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_object("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l4a.clone();
s4a = l5a.clone();
s5a = l6a.clone();
s6a = l1a.clone();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c70::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
257 => {
pc = 267; continue 'run;
}
260 => {
l4a = s0a.take();
s0a = l4a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
265 => {
l4a = s0a.take();
pc = 267; continue 'run;
}
267 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 260; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 265; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s1i = l0i;
s2a = l2a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 20; continue 'run;
}
11 => {
s0a = l1a.clone();
s1i = l0i;
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c71::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "INSTANCE", Value::R(s0a.clone()))?;
s0a = rt.invoke(Call::Static, "java/lang/invoke/MethodHandles", "lookup", "()Ljava/lang/invoke/MethodHandles$Lookup;", &[])?.r();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", Value::R(s0a.clone()))?;
s0a = None;
l0a = s0a.take();
s0a = None;
l1a = s0a.take();
s0a = None;
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", "Ljava/lang/invoke/MethodHandles$Lookup;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(Obj::class("java/lang/Class"));
s2a = Some(rt.intern("isRecord"));
s3a = match rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = match rt.invoke(Call::Static, "java/lang/invoke/MethodType", "methodType", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandles$Lookup", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l0a = s0a.take();
s0a = Some(rt.intern("java.lang.reflect.RecordComponent"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
s1i = 0i32;
s0a = match rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", "Ljava/lang/invoke/MethodHandles$Lookup;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(Obj::class("java/lang/Class"));
s2a = Some(rt.intern("getRecordComponents"));
s3a = l6a.clone();
s3a = match rt.invoke(Call::Static, "java/lang/invoke/MethodType", "methodType", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandles$Lookup", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", "Ljava/lang/invoke/MethodHandles$Lookup;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l5a.clone();
s2a = Some(rt.intern("getAnnotatedType"));
s3a = Some(Obj::class("java/lang/reflect/AnnotatedType"));
s3a = match rt.invoke(Call::Static, "java/lang/invoke/MethodType", "methodType", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandles$Lookup", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", "Ljava/lang/invoke/MethodHandles$Lookup;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l5a.clone();
s2a = Some(rt.intern("getAccessor"));
s3a = Some(Obj::class("java/lang/reflect/Method"));
s3a = match rt.invoke(Call::Static, "java/lang/invoke/MethodType", "methodType", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandles$Lookup", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = match rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "LOOKUP", "Ljava/lang/invoke/MethodHandles$Lookup;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l5a.clone();
s2a = Some(rt.intern("getName"));
s3a = Some(Obj::class("java/lang/String"));
s3a = match rt.invoke(Call::Static, "java/lang/invoke/MethodType", "methodType", "(Ljava/lang/Class;)Ljava/lang/invoke/MethodType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/invoke/MethodHandles$Lookup", "findVirtual", "(Ljava/lang/Class;Ljava/lang/String;Ljava/lang/invoke/MethodType;)Ljava/lang/invoke/MethodHandle;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 132; continue 'run;
}
130 => {
l5a = s0a.take();
pc = 132; continue 'run;
}
132 => {
s0a = l0a.clone();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_IS_RECORD", Value::R(s0a.clone()))?;
s0a = l1a.clone();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "CLASS_GET_RECORD_COMPONENTS", Value::R(s0a.clone()))?;
s0a = l2a.clone();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ANNOTATED_TYPE", Value::R(s0a.clone()))?;
s0a = l3a.clone();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_NAME", Value::R(s0a.clone()))?;
s0a = l4a.clone();
rt.put_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "RECORD_COMPONENT_GET_ACCESSOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 130; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/FieldDiscoverer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "discover", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector<[Ljava/lang/Object;TV;>;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<[Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$discover$1", descriptor: "(Ljava/lang/reflect/Method;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$discover$0", descriptor: "(I[Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/Supplier;)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INSTANCE", descriptor: "Lorg/spongepowered/configurate/objectmapping/RecordFieldDiscoverer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "LOOKUP", descriptor: "Ljava/lang/invoke/MethodHandles$Lookup;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CLASS_IS_RECORD", descriptor: "Ljava/lang/invoke/MethodHandle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CLASS_GET_RECORD_COMPONENTS", descriptor: "Ljava/lang/invoke/MethodHandle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RECORD_COMPONENT_GET_ANNOTATED_TYPE", descriptor: "Ljava/lang/invoke/MethodHandle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RECORD_COMPONENT_GET_NAME", descriptor: "Ljava/lang/invoke/MethodHandle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RECORD_COMPONENT_GET_ACCESSOR", descriptor: "Ljava/lang/invoke/MethodHandle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<[Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
