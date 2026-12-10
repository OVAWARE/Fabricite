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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l3a.clone();
s1a = Some(rt.intern("options"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = 1i32;
pc = 20; continue 'run;
}
19 => {
s0i = 0i32;
pc = 20; continue 'run;
}
20 => {
s1a = l2a.clone();
if s1a.is_some() { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s1i = 1i32;
pc = 29; continue 'run;
}
28 => {
s1i = 0i32;
pc = 29; continue 'run;
}
29 => {
if s0i == s1i { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("A node's key and parent must share the same nullability status"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "options", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.init("org/spongepowered/configurate/NullConfigValue").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c27::m0, &[]))?.r();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/concurrent/ConcurrentHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/concurrent/ConcurrentHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_some() { pc = 84; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
pc = 84; continue 'run;
}
84 => {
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "options", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s1a)?.r();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ConfigValue;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/concurrent/ConcurrentHashMap")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
s3a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", "Ljava/util/Map;", &s3a)?.r();
rt.invoke(Call::Special, "java/util/concurrent/ConcurrentHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = Some(rt.intern("defValue"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 28; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 28; continue 'run;
}
28 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = l1a.clone();
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = Some(rt.intern("Raw types are not supported"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
26 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/NullConfigValue"));
if s0i == 0 { pc = 87; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 85; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 85; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "options", "Lorg/spongepowered/configurate/ConfigurationOptions;", &s2a)?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "emptyValue", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 85; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.init("org/spongepowered/configurate/AbstractConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
85 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
87 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 115; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
113 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
115 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
127 => {
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "org/spongepowered/configurate/AbstractConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initType", "(Ljava/lang/reflect/Type;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 127; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ConfigurationNode"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "from", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 62; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
if s0a.is_none() { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 48; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 57; continue 'run;
}
48 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "removeChild", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 57; continue 'run;
}
57 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i != 0 { pc = 76; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i == 0 { pc = 87; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
87 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "set", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", "Ljava/util/Map;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/Map", "clear", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "ownHints", "()Ljava/util/Map;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/Map", "putAll", "(Ljava/util/Map;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isList", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 159; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("org/spongepowered/configurate/ListConfigValue")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = s0a.clone(); 
l3a = s1a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenList", "()Ljava/util/List;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 74; continue 'run;
}
74 => {
s0i = l5i;
s1a = l4a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i >= s1i { pc = 139; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l0a.clone();
s1i = l5i;
s1a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
s1i = 1i32;
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l6a.clone();
s1a = l4a.clone();
s2i = l5i;
s1a = match rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "from", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = l2a.clone();
s1i = l5i;
s1a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = l6a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ListConfigValue", "putChild", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5i = l5i.wrapping_add(1i32);
pc = 74; continue 'run;
}
139 => {
s0a = l3a.clone();
pc = 151; continue 'run;
}
144 => {
l7a = s0a.take();
s0a = l3a.clone();
s0a = l7a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
151 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone()))?;
pc = 311; continue 'run;
}
159 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 300; continue 'run; }
pc = 168; continue 'run;
}
168 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("org/spongepowered/configurate/MapConfigValue")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = s0a.clone(); 
l3a = s1a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
pc = 206; continue 'run;
}
206 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 280; continue 'run; }
pc = 216; continue 'run;
}
216 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/util/Map$Entry") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
s1i = 1i32;
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l6a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "from", "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = l2a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l6a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/MapConfigValue", "putChild", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
pc = 206; continue 'run;
}
280 => {
s0a = l3a.clone();
pc = 292; continue 'run;
}
285 => {
l8a = s0a.take();
s0a = l3a.clone();
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
292 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone()))?;
pc = 311; continue 'run;
}
300 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 311; continue 'run;
}
311 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 144; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 285; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ConfigurationNode"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Cannot set a node as the raw value of another node"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
l3a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
l5a = s1a.take();
l4a = s0a.take();
s0i = l2i;
if s0i == 0 { pc = 49; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/NullConfigValue"));
if s0i != 0 { pc = 49; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l3a.clone();
return Ok(Value::Void);
}
49 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 80; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ListConfigValue"));
if s0i != 0 { pc = 132; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = match rt.new_object("org/spongepowered/configurate/ListConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l5a = s0a.take();
pc = 132; continue 'run;
}
80 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i == 0 { pc = 111; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/MapConfigValue"));
if s0i != 0 { pc = 132; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = match rt.new_object("org/spongepowered/configurate/MapConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l5a = s0a.take();
pc = 132; continue 'run;
}
111 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ScalarConfigValue"));
if s0i != 0 { pc = 132; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = match rt.new_object("org/spongepowered/configurate/ScalarConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c30::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l5a = s0a.take();
pc = 132; continue 'run;
}
132 => {
s0a = l5a.clone();
s1a = l1a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "set", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s1a = l5a.clone();
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l3a.clone();
pc = 158; continue 'run;
}
151 => {
l6a = s0a.take();
s0a = l3a.clone();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
158 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 151; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 151; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 39; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
if s0a.is_none() { pc = 20; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 27; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 36; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "removeChild", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 36; continue 'run;
}
36 => {
pc = 45; continue 'run;
}
39 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ScalarConfigValue"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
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
if s0i >= s1i { pc = 50; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s2a = l1a.clone();
s2a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c1::m63, descriptor: "([Ljava/lang/Object;)Ljava/lang/String;", is_static: true }, vec![Value::R(s2a.clone())]);
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "child", "(Ljava/lang/Object;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l2a = s0a.take();
l5i = l5i.wrapping_add(1i32);
pc = 14; continue 'run;
}
50 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", "Z", &s0a)?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/NullConfigValue"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ListConfigValue"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/MapConfigValue"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ListConfigValue"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ListConfigValue")?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ListConfigValue", "unwrapped", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
pc = 25; continue 'run;
}
22 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/MapConfigValue"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/MapConfigValue")?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/MapConfigValue", "unwrapped", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
pc = 25; continue 'run;
}
22 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "child", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 67; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = l2i;
if s0i == 0 { pc = 61; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = s2a.clone(); 
l3a = s3a.take();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "putChildIfAbsent", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 53; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l4a.clone();
l3a = s0a.take();
pc = 58; continue 'run;
}
53 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachChild", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 58; continue 'run;
}
58 => {
pc = 67; continue 'run;
}
61 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 67; continue 'run;
}
67 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s1a = l1a.clone();
s2a = None;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "putChild", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("org/spongepowered/configurate/AbstractConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m24, &[Value::R(s0a.clone())]))?.r();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "UNALLOCATED_IDX", "Ljava/lang/Object;")?.r();
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "child", "(Ljava/lang/Object;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "parent", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.init("org/spongepowered/configurate/NodePath").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c25::m3, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = rt.new_object("java/util/ArrayDeque")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayDeque", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "key", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/Deque", "addFirst", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "parent", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ScopedConfigurationNode")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "parent", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 26; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l2a.clone();
s0a = rt.init("org/spongepowered/configurate/NodePath").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c25::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = None;
pc = 17; continue 'run;
}
13 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
pc = 17; continue 'run;
}
17 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "options", "Lorg/spongepowered/configurate/ConfigurationOptions;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 25; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "parentEnsureAttached", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachChildIfAbsent", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "parent", &s1a, Value::R(s2a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", "Z", &s0a)?.i();
if s0i != 0 { pc = 24; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "parentEnsureAttached", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "attachChild", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m36, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("This parent is not currently attached. This is an internal state violation."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "parentEnsureAttached", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 72; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Child "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" path is not a direct parent of me ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "path", "()Lorg/spongepowered/configurate/NodePath;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("), cannot attach"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
72 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
l5a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
l3a = s1a.take();
l4a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/MapConfigValue"));
if s0i == 0 { pc = 118; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l1a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("org/spongepowered/configurate/ListConfigValue", "UNALLOCATED_IDX", "Ljava/lang/Object;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 193; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = match rt.new_object("org/spongepowered/configurate/ListConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
pc = 193; continue 'run;
}
118 => {
s0a = l1a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.init("org/spongepowered/configurate/ListConfigValue").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m0, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 180; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/NullConfigValue"));
if s0i == 0 { pc = 151; continue 'run; }
pc = 135; continue 'run;
}
135 => {
s0a = match rt.new_object("org/spongepowered/configurate/ListConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
pc = 193; continue 'run;
}
151 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ListConfigValue"));
if s0i != 0 { pc = 193; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = match rt.new_object("org/spongepowered/configurate/ListConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l3a.clone();
s3a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "get", "()Ljava/lang/Object;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
pc = 193; continue 'run;
}
180 => {
s0a = match rt.new_object("org/spongepowered/configurate/MapConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "implSelf", "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.enter(crate::m1_org_spongepowered_configurate_core::c24::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
pc = 193; continue 'run;
}
193 => {
s0a = l1a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_some() { pc = 214; continue 'run; }
pc = 204; continue 'run;
}
204 => {
s0a = match rt.new_object("java/lang/IllegalArgumentException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("Cannot attach a child with null key"));
match rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
214 => {
s0i = l2i;
if s0i == 0 { pc = 244; continue 'run; }
pc = 218; continue 'run;
}
218 => {
s0a = l4a.clone();
s1a = l6a.clone();
s2a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "putChildIfAbsent", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 241; continue 'run; }
pc = 235; continue 'run;
}
235 => {
s0a = l7a.clone();
s1a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
241 => {
pc = 258; continue 'run;
}
244 => {
s0a = l4a.clone();
s1a = l6a.clone();
s2a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "putChild", "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.init("org/spongepowered/configurate/AbstractConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c1::m24, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
pc = 258; continue 'run;
}
258 => {
s0a = l0a.clone();
s1a = l4a.clone();
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l5a.clone();
pc = 278; continue 'run;
}
270 => {
l8a = s0a.take();
s0a = l5a.clone();
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
278 => {
s0a = l4a.clone();
s1a = l3a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 290; continue 'run; }
pc = 284; continue 'run;
}
284 => {
s0a = l3a.clone();
rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 290; continue 'run;
}
290 => {
s0a = l1a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 270; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 270; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = match rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = match rt.init("org/spongepowered/configurate/NullConfigValue").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c27::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l2a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigValue", "clear", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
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

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "hints", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/AbstractConfigurationNode"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0i = 1i32;
pc = 54; continue 'run;
}
53 => {
s0i = 0i32;
pc = 54; continue 'run;
}
54 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s0a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "hashCode", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s1a)?.r();
s1i = rt.invoke(Call::Static, "java/util/Objects", "hashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("AbstractConfigurationNode{key="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", value="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AbstractConfigurationNode", "value", "Lorg/spongepowered/configurate/ConfigValue;", &s1a)?.r();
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

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "copy", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "appendListNode", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("element in path "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/AbstractConfigurationNode",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ScopedConfigurationNode"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;Lorg/spongepowered/configurate/ConfigurationOptions;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/lang/Object;TA;Lorg/spongepowered/configurate/ConfigurationOptions;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(TA;TA;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "storeDefault", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/reflect/Type;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "insertNewValue", descriptor: "(Ljava/lang/Object;Z)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "rawScalar", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x91, signature: Some("([Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "(Ljava/lang/Iterable;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Iterable<*>;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasChild", descriptor: "([Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x91, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasChild", descriptor: "(Ljava/lang/Iterable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "virtual", descriptor: "()Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNull", descriptor: "()Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isList", descriptor: "()Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isMap", descriptor: "()Z", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "childrenList", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/List<TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "childrenMap", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/Map<Ljava/lang/Object;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Z", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "child", descriptor: "(Ljava/lang/Object;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(Ljava/lang/Object;Z)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeChild", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "detachIfNonNull", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: true, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;T:Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TT;>;>(TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendListNode", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "key", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "options", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "parentEnsureAttached", descriptor: "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "attachIfNecessary", descriptor: "()V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "attachChildIfAbsent", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "attachChild", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("(TA;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "attachChild", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(TA;Z)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationVisitor<TS;TT;TE;>;TS;)TT;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe<TS;TT;>;TS;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "visitInternal", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationVisitor<TS;TT;TE;>;TS;)TT;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;TV;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ownHint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ownHints", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/Map<Lorg/spongepowered/configurate/RepresentationHint<*>;*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "implSelf", descriptor: "()Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("()TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendListNode", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "(Ljava/lang/Iterable;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hasChild$3", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$hasChild$2", descriptor: "([Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$node$1", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$node$0", descriptor: "([Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "options", descriptor: "Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "attached", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "key", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: None, annotations: &[] } }, FieldInfo { name: "parent", descriptor: "Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("TA;"), annotations: &[] } }, FieldInfo { name: "value", descriptor: "Lorg/spongepowered/configurate/ConfigValue;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: Some("Lorg/spongepowered/configurate/ConfigValue<TN;TA;>;"), annotations: &[] } }, FieldInfo { name: "hints", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Map<Lorg/spongepowered/configurate/RepresentationHint<*>;Ljava/lang/Object;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;A:Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TA;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;"), annotations: &[] },
    record: &[],
};
