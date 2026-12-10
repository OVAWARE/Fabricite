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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "fields", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "instanceFactory", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c69::m10, descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "load0", "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/util/CheckedFunction;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "instanceFactory", "Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory", "begin", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "fields", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 27; continue 'run;
}
27 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 272; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/FieldData")?;
l7a = s0a.take();
s0a = l7a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolveNode", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_some() { pc = 65; continue 'run; }
pc = 62; continue 'run;
}
62 => {
pc = 27; continue 'run;
}
65 => {
s0a = l7a.clone();
s1a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "serializerFrom", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l9a = s0a.take();
s0a = l8a.clone();
s0i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isNull", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 88; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = None;
pc = 107; continue 'run;
}
88 => {
s0a = l9a.clone();
s1a = l7a.clone();
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = l8a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 107; continue 'run;
}
107 => {
l10a = s0a.take();
s0a = l7a.clone();
s1a = l10a.clone();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "validate", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l10a.clone();
if s0a.is_some() { pc = 150; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l8a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 150; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = l9a.clone();
s1a = l7a.clone();
s2a = l8a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c69::m9, descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializer;Lorg/spongepowered/configurate/objectmapping/FieldData;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]);
l11a = s0a.take();
pc = 157; continue 'run;
}
150 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c69::m8, descriptor: "()Ljava/lang/Object;", is_static: true }, vec![]);
l11a = s0a.take();
pc = 157; continue 'run;
}
157 => {
s0a = l7a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "deserializer", "()Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l3a.clone();
s2a = l10a.clone();
s3a = l11a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldData$Deserializer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l10a.clone();
if s0a.is_some() { pc = 213; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 213; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 203; continue 'run; }
pc = 194; continue 'run;
}
194 => {
s0a = match rt.new_object("java/util/ArrayList") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
pc = 203; continue 'run;
}
203 => {
s0a = l4a.clone();
s1a = l7a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 213; continue 'run;
}
213 => {
pc = 269; continue 'run;
}
216 => {
l9a = s0a.take();
s0a = l9a.clone();
s1a = l8a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "org/spongepowered/configurate/ConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l9a.clone();
s1a = l7a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initType", "(Ljava/lang/reflect/Type;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
if s0a.is_some() { pc = 262; continue 'run; }
pc = 255; continue 'run;
}
255 => {
s0a = l9a.clone();
l5a = s0a.take();
pc = 269; continue 'run;
}
262 => {
s0a = l5a.clone();
s1a = l9a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 269; continue 'run;
}
269 => {
pc = 27; continue 'run;
}
272 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 280; continue 'run; }
pc = 277; continue 'run;
}
277 => {
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
280 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l6a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 337; continue 'run; }
pc = 294; continue 'run;
}
294 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 303; continue 'run;
}
303 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 337; continue 'run; }
pc = 313; continue 'run;
}
313 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/FieldData")?;
l8a = s0a.take();
s0a = l0a.clone();
s1a = l8a.clone();
s2a = l6a.clone();
s3a = l1a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c69::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 303; continue 'run;
}
337 => {
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 216; continue 'run; } return Err(thrown); }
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "fields", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/FieldData")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c69::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 10; continue 'run;
}
41 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 60; continue 'run;
}
60 => {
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
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolveNode", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 12; continue 'run;
}
12 => {
return Ok(Value::Void);
}
13 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "serializer", "()Lorg/spongepowered/configurate/util/CheckedFunction;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
pc = 56; continue 'run;
}
28 => {
l6a = s0a.take();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
33 => {
l6a = s0a.take();
s0a = match rt.new_object("org/spongepowered/configurate/serialize/SerializationException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l1a.clone();
s3a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = l6a.clone();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
56 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 73; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l4a.clone();
s1a = None;
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
pc = 148; continue 'run;
}
73 => {
s0a = l1a.clone();
s1a = l4a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "serializerFrom", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l5a.clone();
s3a = l4a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "processors", "()Ljava/util/List;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l7a = s0a.take();
pc = 112; continue 'run;
}
112 => {
s0a = l7a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 148; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l7a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/meta/Processor") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l8a = s0a.take();
s0a = l8a.clone();
s1a = l5a.clone();
s2a = l4a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Processor", "process", "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 112; continue 'run;
}
148 => {
pc = 187; continue 'run;
}
151 => {
l5a = s0a.take();
s0a = l5a.clone();
s1a = l4a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "org/spongepowered/configurate/ConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initType", "(Ljava/lang/reflect/Type;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
187 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 28; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 33; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 151; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 151; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "emptyValue", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperImpl", "instanceFactory", "Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory", "complete", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapperImpl",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/ObjectMapper"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;Ljava/util/List;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/reflect/Type;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TV;>;>;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<TI;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "load0", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/util/CheckedFunction;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/util/CheckedFunction<TI;TV;Lorg/spongepowered/configurate/serialize/SerializationException;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "save", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "saveSingle", descriptor: "(Lorg/spongepowered/configurate/objectmapping/FieldData;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TV;>;TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "fields", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mappedType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canCreateInstances", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$load0$2", descriptor: "()Ljava/lang/Object;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$load0$1", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializer;Lorg/spongepowered/configurate/objectmapping/FieldData;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$load$0", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "type", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "fields", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TV;>;>;"), annotations: &[] } }, FieldInfo { name: "instanceFactory", descriptor: "Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<TI;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("<I:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/ObjectMapper<TV;>;"), annotations: &[] },
    record: &[],
};
