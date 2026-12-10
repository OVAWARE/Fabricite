#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$1")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c64::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "mappers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m11, &[Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "resolverFactories", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "resolverFactories", "Ljava/util/List;", &s0a)?.r();
rt.invoke(Call::Static, "java/util/Collections", "reverse", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m12, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 63; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "resolverFactories", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory", "make", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m16, descriptor: "(Lorg/spongepowered/configurate/util/NamingScheme;Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true }, vec![Value::R(s1a.clone())]);
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m13, &[Value::R(s3a.clone())]))?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "fieldDiscoverers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "fieldDiscoverers", "Ljava/util/List;", &s0a)?.r();
rt.invoke(Call::Static, "java/util/Collections", "reverse", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "constraints", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s0a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m14, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 106; continue 'run;
}
106 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 159; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/Definition")?;
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "constraints", "Ljava/util/Map;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "annotation", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m15, descriptor: "(Ljava/lang/Class;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/Map", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 106; continue 'run;
}
159 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "constraints", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Static, owner: "java/util/Collections", name: "reverse", descriptor: "(Ljava/util/List;)V" }, vec![]);
rt.invoke(Call::Interface, "java/util/Collection", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "processors", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s0a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m15, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 199; continue 'run;
}
199 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 252; continue 'run; }
pc = 208; continue 'run;
}
208 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/Definition")?;
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "processors", "Ljava/util/Map;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "annotation", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m14, descriptor: "(Ljava/lang/Class;)Ljava/util/List;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/Map", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 199; continue 'run;
}
252 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "processors", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Static, owner: "java/util/Collections", name: "reverse", descriptor: "(Ljava/util/List;)V" }, vec![]);
rt.invoke(Call::Interface, "java/util/Collection", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("Raw types are not supported!"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "mappers", "Ljava/util/Map;", &s0a)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "mappers", "Ljava/util/Map;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m3, descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false }, vec![Value::R(s2a.clone())]);
s0a = match rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/ObjectMapper") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
52 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 52; continue 'run; }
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
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "fieldDiscoverers", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/FieldDiscoverer")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 45; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
45 => {
pc = 10; continue 'run;
}
48 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Could not find factory for type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut l4a: Ref = None;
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s1a.clone())]))?.r();
s2a = l0a.clone();
s3a = l3a.clone();
s2a = rt.make_lambda("org/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector", "accept", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m13, descriptor: "(Ljava/util/List;Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", is_static: false }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/FieldDiscoverer", "discover", "(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperImpl$Mutable")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s4a = rt.check_cast(s4a.take(), "org/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory")?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c68::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c69::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l7a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "resolverFactories", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory")?;
l9a = s0a.take();
s0a = l9a.clone();
s1a = l2a.clone();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory", "make", "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 68; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l10a.clone();
s1a = rt.get_static("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "SKIP_FIELD", "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 71; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l10a.clone();
l7a = s0a.take();
pc = 71; continue 'run;
}
68 => {
pc = 14; continue 'run;
}
71 => {
s0a = l7a.clone();
if s0a.is_some() { pc = 77; continue 'run; }
pc = 76; continue 'run;
}
76 => {
return Ok(Value::Void);
}
77 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m2, &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l9a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l10a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedElement", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
s0i = rt.array_length(&s0a)?;
l12i = s0i;
s0i = 0i32;
l13i = s0i;
pc = 123; continue 'run;
}
123 => {
s0i = l13i;
s1i = l12i;
if s0i >= s1i { pc = 347; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = l11a.clone();
s1i = l13i;
s0a = rt.array_load(&s0a, s1i)?.r();
l14a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "constraints", "Ljava/util/Map;", &s0a)?.r();
s1a = l14a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l15a = s0a.take();
s0a = l15a.clone();
if s0a.is_none() { pc = 239; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0a = l15a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l16a = s0a.take();
pc = 172; continue 'run;
}
172 => {
s0a = l16a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 239; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0a = l16a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/Definition")?;
l17a = s0a.take();
s0a = l17a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "type", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l8a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 236; continue 'run; }
pc = 207; continue 'run;
}
207 => {
s0a = l9a.clone();
s1a = l17a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "factory", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/objectmapping/meta/Constraint$Factory")?;
s2a = l14a.clone();
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Constraint$Factory", "make", "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 236; continue 'run;
}
236 => {
pc = 172; continue 'run;
}
239 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "processors", "Ljava/util/Map;", &s0a)?.r();
s1a = l14a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l16a = s0a.take();
s0a = l16a.clone();
if s0a.is_none() { pc = 341; continue 'run; }
pc = 265; continue 'run;
}
265 => {
s0a = l16a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l17a = s0a.take();
pc = 274; continue 'run;
}
274 => {
s0a = l17a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 341; continue 'run; }
pc = 284; continue 'run;
}
284 => {
s0a = l17a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/Definition")?;
l18a = s0a.take();
s0a = l18a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "type", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l8a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 338; continue 'run; }
pc = 309; continue 'run;
}
309 => {
s0a = l10a.clone();
s1a = l18a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "factory", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/objectmapping/meta/Processor$Factory")?;
s2a = l14a.clone();
s3a = l3a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Processor$Factory", "make", "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Processor;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 338; continue 'run;
}
338 => {
pc = 274; continue 'run;
}
341 => {
l13i = l13i.wrapping_add(1i32);
pc = 123; continue 'run;
}
347 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = l9a.clone();
s4a = l10a.clone();
s5a = l5a.clone();
s6a = l6a.clone();
s7a = l7a.clone();
s1a = rt.init("org/spongepowered/configurate/objectmapping/FieldData").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c52::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s4i = 1i32;
s4a = rt.new_ref_array("java/lang/Object", s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7a = Some(rt.intern("__class__"));
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s3a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper", "load", "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isAbstract", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 134; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = Some(rt.intern("No available configured type for instances of this type"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
41 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 83; continue 'run;
}
50 => {
l6a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Unknown class of object "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l3a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l6a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m8, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
83 => {
s0a = l2a.clone();
s1a = l4a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 137; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Configured type "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l3a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern(" does not extend "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l5a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/Class", "getCanonicalName", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
s0a = l2a.clone();
l4a = s0a.take();
pc = 137; continue 'run;
}
137 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassNotFoundException") { s0a = Some(thrown.0); pc = 50; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 63; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l3a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(rt.intern("__class__"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = None;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 62; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l3a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(rt.intern("__class__"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 62; continue 'run;
}
62 => {
return Ok(Value::Void);
}
63 => {
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 88; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isAbstract", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 129; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l3a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(rt.intern("__class__"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "get", "(Ljava/lang/Class;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 136; continue 'run;
}
129 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 136; continue 'run;
}
136 => {
s0a = l5a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper", "save", "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s2i = 0i32;
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "(Z)Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.init("org/spongepowered/configurate/BasicConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c8::m3, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper", "load", "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
l3a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 19; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s2a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m12, descriptor: "(Lorg/spongepowered/configurate/util/CheckedFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = match rt.invoke(Call::Interface, "java/util/Map", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$StacklessWrapper", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Exception")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$StacklessWrapper") { s0a = Some(thrown.0); pc = 14; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c65::m0, &[Value::R(s1a.clone())])?;
s1a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "LOWER_CASE_DASHED", "Lorg/spongepowered/configurate/util/NamingSchemes;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder", "defaultNamingScheme", "(Lorg/spongepowered/configurate/util/NamingScheme;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/meta/NodeResolver").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c79::m1, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addNodeResolver", "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/meta/NodeResolver").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c79::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addNodeResolver", "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/meta/NodeResolver").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c79::m5, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addNodeResolver", "(Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Comment"));
s2a = rt.init("org/spongepowered/configurate/objectmapping/meta/Processor").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c81::m1, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addProcessor", "(Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Matches"));
s2a = Some(Obj::class("java/lang/String"));
s3a = rt.init("org/spongepowered/configurate/objectmapping/meta/Constraint").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c74::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addConstraint", "(Ljava/lang/Class;Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/meta/Required"));
s2a = rt.init("org/spongepowered/configurate/objectmapping/meta/Constraint").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c74::m1, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addConstraint", "(Ljava/lang/Class;Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/FieldDiscoverer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c56::m3, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addDiscoverer", "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/FieldDiscoverer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c56::m0, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "addDiscoverer", "(Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/RuntimeException"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/RuntimeException")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = rt.new_object("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$StacklessWrapper")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c66::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 8; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s5a = l5a.clone();
s6a = l6a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/util/NamingScheme", "coerce", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/NodeResolver", "resolve", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c67::m17, descriptor: "(Ljava/lang/String;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true }, vec![Value::R(s0a.clone())]);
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c67::m11, &[]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder", "build", "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;", &[Value::R(s0a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "INSTANCE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/ObjectMapper$Factory", "org/spongepowered/configurate/serialize/TypeSerializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl$Builder;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asTypeSerializer", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lorg/spongepowered/configurate/serialize/TypeSerializer<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeMapper", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newMapper", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<I:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<TI;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeData", descriptor: "(Ljava/util/List;Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TO;>;>;Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer<TI;>;Lorg/spongepowered/configurate/util/CheckedFunction<TO;Ljava/lang/Object;Ljava/lang/Exception;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "instantiableType", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/reflect/Type;Ljava/lang/String;)Ljava/lang/reflect/Type;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeFromMap", descriptor: "(Ljava/util/Map;Ljava/lang/Object;Lorg/spongepowered/configurate/util/CheckedFunction;)Ljava/lang/Object;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;E:Ljava/lang/Exception;>(Ljava/util/Map<TK;TV;>;TK;Lorg/spongepowered/configurate/util/CheckedFunction<TK;TV;TE;>;)TV;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultBuilder", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$computeFromMap$5", descriptor: "(Lorg/spongepowered/configurate/util/CheckedFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newMapper$4", descriptor: "(Ljava/util/List;Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/lang/reflect/AnnotatedElement;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;)V", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$3", descriptor: "(Ljava/lang/Class;)Ljava/util/List;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$2", descriptor: "(Ljava/lang/Class;)Ljava/util/List;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$1", descriptor: "(Lorg/spongepowered/configurate/util/NamingScheme;Ljava/lang/String;Ljava/lang/reflect/AnnotatedElement;)Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(Ljava/lang/String;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "MAXIMUM_MAPPERS_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "mappers", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/objectmapping/ObjectMapper<*>;>;"), annotations: &[] } }, FieldInfo { name: "resolverFactories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver$Factory;>;"), annotations: &[] } }, FieldInfo { name: "fieldDiscoverers", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;>;"), annotations: &[] } }, FieldInfo { name: "constraints", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/Definition<**+Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<**>;>;>;>;"), annotations: &[] } }, FieldInfo { name: "processors", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/Class<+Ljava/lang/annotation/Annotation;>;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/Definition<**+Lorg/spongepowered/configurate/objectmapping/meta/Processor$Factory<**>;>;>;>;"), annotations: &[] } }, FieldInfo { name: "CLASS_KEY", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("__class__")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INSTANCE", descriptor: "Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;Lorg/spongepowered/configurate/serialize/TypeSerializer<Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
