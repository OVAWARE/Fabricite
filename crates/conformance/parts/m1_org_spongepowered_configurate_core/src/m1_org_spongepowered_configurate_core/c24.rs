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
rt.put_field("org/spongepowered/configurate/MapConfigValue", "holder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m1, &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/MapConfigValue", "values", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "holder", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/util/MapFactory", "create", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/concurrent/ConcurrentMap"));
if s0i != 0 { pc = 28; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "synchronizedMap", "(Ljava/util/Map;)Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
28 => {
s0a = l1a.clone();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 23; continue 'run;
}
70 => {
s0a = l1a.clone();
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c24::m17, descriptor: "(Ljava/util/Map;Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: true }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "java/util/Map", "forEach", "(Ljava/util/function/BiConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i == 0 { pc = 150; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m1, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 114; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 60; continue 'run; }
pc = 57; continue 'run;
}
57 => {
pc = 27; continue 'run;
}
60 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "holder", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l5a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 27; continue 'run;
}
114 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
l3a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
match rt.put_field("org/spongepowered/configurate/MapConfigValue", "values", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s1a = l4a.clone();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l3a.clone();
pc = 147; continue 'run;
}
140 => {
l6a = s0a.take();
s0a = l3a.clone();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
147 => {
pc = 160; continue 'run;
}
150 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Map configuration values can only be set to values of type Map"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
160 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 140; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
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
s0a = rt.new_object("org/spongepowered/configurate/MapConfigValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 24; continue 'run;
}
78 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
l3a = s0a.take();
s0a = l3a.clone();
s1i = 0i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "parent", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "holder", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 54; continue 'run;
}
54 => {
pc = 12; continue 'run;
}
57 => {
return Ok(Value::Void);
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
l1a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l0a.clone();
s1a = match rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m1, &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("org/spongepowered/configurate/MapConfigValue", "values", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s1a = l2a.clone();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l1a.clone();
pc = 32; continue 'run;
}
27 => {
l3a = s0a.take();
s0a = l1a.clone();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
32 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 27; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/MapConfigValue"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/MapConfigValue")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("MapConfigValue{values="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/MapConfigValue", "values", "Ljava/util/Map;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 125i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/MapConfigValue", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/MapConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/MapConfigValue",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ConfigValue"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TA;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "newMap", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Ljava/util/Map<Ljava/lang/Object;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map<Ljava/lang/Object;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putChild", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "putChildIfAbsent", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "child", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterateChildren", descriptor: "()Ljava/lang/Iterable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/lang/Iterable<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/MapConfigValue;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TA;)Lorg/spongepowered/configurate/MapConfigValue<TN;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "detachChildren", descriptor: "(Ljava/util/Map;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Map<Ljava/lang/Object;+Lorg/spongepowered/configurate/AbstractConfigurationNode<**>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ConfigValue;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$unwrapped$0", descriptor: "(Ljava/util/Map;Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "holder", descriptor: "Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TA;"), annotations: &[] } }, FieldInfo { name: "values", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: Some("Ljava/util/Map<Ljava/lang/Object;TA;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;A:Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TA;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigValue<TN;TA;>;"), annotations: &[] },
    record: &[],
};
