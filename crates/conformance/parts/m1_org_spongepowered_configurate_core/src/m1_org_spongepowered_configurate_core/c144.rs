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
let mut s1i: i32 = 0i32;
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
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 299; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 35; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("Raw types are not supported for collections"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
35 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
s1i = 2i32;
if s0i == s1i { pc = 64; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("Map expected two type arguments!"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 1i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 152; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("No type serializer available for key type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l5a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
152 => {
s0a = l8a.clone();
if s0a.is_some() { pc = 186; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("No type serializer available for value type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
186 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("org/spongepowered/configurate/BasicConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c8::m3, &[Value::R(s0a.clone())]))?.r();
l9a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
pc = 215; continue 'run;
}
215 => {
s0a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 299; continue 'run; }
pc = 225; continue 'run;
}
225 => {
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l11a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s2a = l5a.clone();
s3a = l9a.clone();
s4a = l11a.clone();
s4a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Interface, "org/spongepowered/configurate/BasicConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = Some(rt.intern("key"));
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l8a.clone();
s3a = l6a.clone();
s4a = l11a.clone();
s4a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
s2a = rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = Some(rt.intern("value"));
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 215; continue 'run;
}
299 => {
s0a = l3a.clone();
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
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("Raw types are not supported for collections"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
s1i = 2i32;
if s0i == s1i { pc = 47; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("Map expected two type arguments!"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
47 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 1i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 135; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("No type serializer available for key type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l5a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
135 => {
s0a = l8a.clone();
if s0a.is_some() { pc = 169; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("No type serializer available for value type "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
169 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 182; continue 'run; }
pc = 173; continue 'run;
}
173 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 195; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0a = l3a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 458; continue 'run;
}
195 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "empty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 222; continue 'run; }
pc = 204; continue 'run;
}
204 => {
s0a = l3a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptySet", "()Ljava/util/Set;", &[])?.r();
l9a = s0a.take();
pc = 242; continue 'run;
}
222 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenMap", "()Ljava/util/Map;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l9a = s0a.take();
pc = 242; continue 'run;
}
242 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("org/spongepowered/configurate/BasicConfigurationNode").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c8::m3, &[Value::R(s0a.clone())]))?.r();
l10a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
pc = 266; continue 'run;
}
266 => {
s0a = l11a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 418; continue 'run; }
pc = 276; continue 'run;
}
276 => {
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l12a = s0a.take();
s0a = l7a.clone();
s1a = l5a.clone();
s2a = l12a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s3a = l10a.clone();
rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/BasicConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("Key must not be null!"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l13a = s0a.take();
s0a = l3a.clone();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l13a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l14a = s0a.take();
s0a = l8a.clone();
s1a = l6a.clone();
s2a = l12a.clone();
s2a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l14a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l9a.clone();
s1a = l13a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 415; continue 'run;
}
368 => {
l15a = s0a.take();
s0a = l15a.clone();
s1a = l14a.clone();
s2a = s1a.clone(); 
s2a = match rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "org/spongepowered/configurate/ConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l9a.clone();
s1a = l13a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 415; continue 'run;
}
400 => {
l16a = s0a.take();
s0a = l9a.clone();
s1a = l13a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l16a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
415 => {
pc = 266; continue 'run;
}
418 => {
s0a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
pc = 427; continue 'run;
}
427 => {
s0a = l11a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 458; continue 'run; }
pc = 437; continue 'run;
}
437 => {
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = l3a.clone();
s1a = l12a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "removeChild", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 427; continue 'run;
}
458 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 368; continue 'run; } s0a = Some(thrown.0); pc = 400; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 400; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/MapSerializer", "emptyValue", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/util/Map;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s2a = rt.check_cast(s2a.take(), "java/util/Map")?;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/MapSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/util/Map;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/MapSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/util/Map;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/MapSerializer$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c143::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/MapSerializer", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/MapSerializer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/serialize/TypeSerializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/util/Map;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/util/Map<**>;"), annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/util/Map;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Ljava/util/Map<**>;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/util/Map;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/util/Map<**>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TYPE", descriptor: "Lio/leangen/geantyref/TypeToken;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lio/leangen/geantyref/TypeToken<Ljava/util/Map<**>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/TypeSerializer<Ljava/util/Map<**>;>;"), annotations: &[] },
    record: &[],
};
