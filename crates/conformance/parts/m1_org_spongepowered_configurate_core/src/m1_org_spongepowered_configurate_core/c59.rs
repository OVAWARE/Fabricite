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
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "instanceFactory", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_some() { pc = 22; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unable to create instances for this type!"));
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "instanceUnavailableErrorMessage", &s0a, Value::R(s1a.clone()))?;
pc = 27; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "instanceUnavailableErrorMessage", &s0a, Value::R(s1a.clone()))?;
pc = 27; continue 'run;
}
27 => {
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
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern("ObjectMapper can only work with concrete types"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "instanceFactory", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/function/Supplier")?;
l4a = s0a.take();
s0a = l1a.clone();
l5a = s0a.take();
s0a = l3a.clone();
l6a = s0a.take();
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c59::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = Some(Obj::class("java/lang/Object"));
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 81; continue 'run; }
pc = 78; continue 'run;
}
78 => {
pc = 93; continue 'run;
}
81 => {
s0a = l5a.clone();
s1a = l6a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l5a = s0a.take();
pc = 54; continue 'run;
}
93 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l4a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", &[Value::R(s0a.clone())])?.r();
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
if s0i >= s1i { pc = 117; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 136i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 48; continue 'run; }
pc = 45; continue 'run;
}
45 => {
pc = 111; continue 'run;
}
48 => {
s0a = l6a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l6a.clone();
s1a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m34, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l7a.clone();
s3i = 2i32;
s3a = rt.new_ref_array("java/lang/reflect/AnnotatedElement", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = l7a.clone();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6a = l6a.clone();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s3a = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m7, &[Value::R(s3a.clone())]))?.r();
s4a = l6a.clone();
s4a = rt.make_lambda("org/spongepowered/configurate/objectmapping/FieldData$Deserializer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/Supplier;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c59::m3, descriptor: "(Ljava/lang/reflect/Field;Ljava/util/Map;Ljava/lang/Object;Ljava/util/function/Supplier;)V", is_static: true }, vec![Value::R(s4a.clone())]);
s5a = l6a.clone();
s6a = s5a.clone(); 
s6a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s6a.clone())])?.r();
s5a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/reflect/Field", name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;" }, vec![Value::R(s5a.clone())]);
rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector", "accept", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
pc = 111; continue 'run;
}
111 => {
l5i = l5i.wrapping_add(1i32);
pc = 20; continue 'run;
}
117 => {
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 16; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 32; continue 'run;
}
16 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$ImplicitProvider")?;
s3a = s2a.clone(); 
s4a = l3a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c58::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 32; continue 'run;
}
32 => {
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = l1a.clone();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c59::m5, descriptor: "(Ljava/lang/reflect/Constructor;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
29 => {
l1a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 29; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 9; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 9; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 9; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "instanceUnavailableErrorMessage", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c59::m4, descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/util/function/Supplier;", is_static: true }, vec![]);
s3a = Some(rt.intern("Objects must have a zero-argument constructor to be able to create new instances"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c59::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "EMPTY_CONSTRUCTOR_INSTANCE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/FieldDiscoverer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/util/CheckedFunction;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Supplier<Ljava/lang/Object;>;Lorg/spongepowered/configurate/serialize/SerializationException;>;Ljava/lang/String;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "discover", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector<Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;TV;>;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "collectFields", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector<Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;*>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$collectFields$2", descriptor: "(Ljava/lang/reflect/Field;Ljava/util/Map;Ljava/lang/Object;Ljava/util/function/Supplier;)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/lang/reflect/AnnotatedType;)Ljava/util/function/Supplier;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/lang/reflect/Constructor;)Ljava/lang/Object;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;)Ljava/lang/String;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_CONSTRUCTOR_INSTANCE", descriptor: "Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "instanceFactory", descriptor: "Lorg/spongepowered/configurate/util/CheckedFunction;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Supplier<Ljava/lang/Object;>;Lorg/spongepowered/configurate/serialize/SerializationException;>;"), annotations: &[] } }, FieldInfo { name: "instanceUnavailableErrorMessage", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;>;"), annotations: &[] },
    record: &[],
};
