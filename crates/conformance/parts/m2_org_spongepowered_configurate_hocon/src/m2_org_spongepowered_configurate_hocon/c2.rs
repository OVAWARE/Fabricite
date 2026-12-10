#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder")?;
s1a = s0a.clone(); 
rt.enter(crate::m2_org_spongepowered_configurate_hocon::c1::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 2i32;
s2a = rt.new_ref_array("org/spongepowered/configurate/loader/CommentHandler", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "HASH", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = rt.get_static("org/spongepowered/configurate/loader/CommentHandlers", "DOUBLE_SLASH", "Lorg/spongepowered/configurate/loader/CommentHandlers;")?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c35::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c1::m7, &[Value::R(s1a.clone())]))?.r();
rt.put_field("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "render", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 38; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = rt.new_object("org/spongepowered/configurate/ConfigurateException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("HOCON can only write nodes that are in map format!"));
rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c14::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
38 => {
return Ok(Value::Void);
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
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = match rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c18::m36, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/Config", "resolve", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 50; continue 'run;
}
15 => {
l4a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/loader/ParsingException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l4a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigException", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s3a.clone())])?.r();
s3i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "lineNumber", "()I", &[Value::R(s3a.clone())])?.i();
s4i = 0i32;
s5a = l4a.clone();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigException", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6a = None;
s7a = l4a.clone();
rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c45::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 68; continue 'run;
}
68 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 129; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
s1a = l1a.clone();
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = l5a.clone();
s5a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s5a.clone())])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/CommentedConfigurationNode")?;
rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 68; continue 'run;
}
129 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException") { s0a = Some(thrown.0); pc = 15; continue 'run; } return Err(thrown); }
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
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "comments", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 65; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "comments", "()Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/List", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m2_org_spongepowered_configurate_hocon::c2::m12, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("\n"));
s2a = rt.invoke(Call::Static, "java/util/stream/Collectors", "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "comment", "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 65; continue 'run;
}
65 => {
s0a = rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader$1", "$SwitchMap$com$typesafe$config$ConfigValueType", "[I")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 104, 2i32 => 205, 3i32 => 290, _ => 291 }; continue 'run;
}
104 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigObject")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 131; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 304; continue 'run;
}
131 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 143; continue 'run;
}
143 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 202; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
s1a = l1a.clone();
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = l4a.clone();
s5a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s5a.clone())])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/CommentedConfigurationNode")?;
rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 143; continue 'run;
}
202 => {
pc = 304; continue 'run;
}
205 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigList")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 232; continue 'run; }
pc = 219; continue 'run;
}
219 => {
s0a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 304; continue 'run;
}
232 => {
s0i = 0i32;
l4i = s0i;
pc = 235; continue 'run;
}
235 => {
s0i = l4i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 287; continue 'run; }
pc = 246; continue 'run;
}
246 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
s1a = l1a.clone();
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5i = l4i;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/CommentedConfigurationNode")?;
rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
l4i = l4i.wrapping_add(1i32);
pc = 235; continue 'run;
}
287 => {
pc = 304; continue 'run;
}
290 => {
return Ok(Value::Void);
}
291 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 304; continue 'run;
}
304 => {
return Ok(Value::Void);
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
s0a = l1a.clone();
s0i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 35; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "virtual", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 27; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 35; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s1a = match rt.get_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "SYSTEM_LINE_SEPARATOR", "Ljava/lang/String;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::Void);
}
35 => {
s0a = l1a.clone();
s0a = match rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m6, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = match rt.get_field("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "render", "Lcom/typesafe/config/ConfigRenderOptions;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "render", "(Lcom/typesafe/config/ConfigRenderOptions;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 72; continue 'run;
}
61 => {
l3a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/ConfigurateException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c14::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
72 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 61; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 61; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 102; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/util/MapFactory", "create", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 41; continue 'run;
}
41 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 94; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
s2a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m6, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 41; continue 'run;
}
94 => {
s0a = l2a.clone();
s0a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m7, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
pc = 192; continue 'run;
}
102 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isList", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 174; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenList", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 131; continue 'run;
}
131 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 166; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s1a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m6, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 131; continue 'run;
}
166 => {
s0a = l2a.clone();
s0a = rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m8, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
pc = 192; continue 'run;
}
174 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "rawScalar", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIGURATE_ORIGIN", "Lcom/typesafe/config/ConfigOrigin;")?.r();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/ConfigValueFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c40::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l1a = s0a.take();
pc = 192; continue 'run;
}
192 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary"));
if s0i == 0 { pc = 243; continue 'run; }
pc = 199; continue 'run;
}
199 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary", "comment", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 243; continue 'run; }
pc = 215; continue 'run;
}
215 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = rt.get_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "CONFIGURATE_LINE_PATTERN", "Ljava/util/regex/Pattern;")?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "split", "(Ljava/lang/CharSequence;)[Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
pc = 243; continue 'run;
}
243 => {
s0a = l1a.clone();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_OBJECT_CONSTRUCTOR", "Ljava/lang/reflect/Constructor;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 2i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIGURATE_ORIGIN", "Lcom/typesafe/config/ConfigOrigin;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4a = l0a.clone();
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
24 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 24; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 24; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 24; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_LIST_CONSTRUCTOR", "Ljava/lang/reflect/Constructor;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 2i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIGURATE_ORIGIN", "Lcom/typesafe/config/ConfigOrigin;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4a = l0a.clone();
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
24 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 24; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 24; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 24; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "NATIVE_TYPES", "Ljava/util/Set;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "(Ljava/util/Set;)Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("org/spongepowered/configurate/CommentedConfigurationNode").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c10::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/CommentedConfigurationNode")?;
s2a = l2a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader", "loadInternal", "(Lorg/spongepowered/configurate/CommentedConfigurationNode;Ljava/io/BufferedReader;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader", "createNode", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/CommentedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("\r"));
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 32; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 32i32;
if s0i != s1i { pc = 32; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "DEFAULT_RENDER_OPTIONS", "Lcom/typesafe/config/ConfigRenderOptions;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
rt.enter(crate::m2_org_spongepowered_configurate_hocon::c2::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "NATIVE_TYPES", "Ljava/util/Set;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 6i32;
s0a = rt.new_ref_array("java/lang/Class", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(Obj::class("java/lang/Double"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(Obj::class("java/lang/Long"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(Obj::class("java/lang/Integer"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = Some(Obj::class("java/lang/Boolean"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = Some(Obj::class("java/lang/String"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = Some(Obj::class("java/lang/Number"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c199::m5, &[Value::R(s0a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "NATIVE_TYPES", Value::R(s0a.clone()))?;
s0a = rt.init("com/typesafe/config/ConfigRenderOptions").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c33::m1, &[]))?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "setOriginComments", "(Z)Lcom/typesafe/config/ConfigRenderOptions;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "setJson", "(Z)Lcom/typesafe/config/ConfigRenderOptions;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
rt.put_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "DEFAULT_RENDER_OPTIONS", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("configurate-hocon"));
s0a = rt.init("com/typesafe/config/ConfigOriginFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c30::m2, &[Value::R(s0a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIGURATE_ORIGIN", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("com.typesafe.config.impl.SimpleConfigObject"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(Obj::class("com/typesafe/config/ConfigValue"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "asSubclass", "(Ljava/lang/Class;)Ljava/lang/Class;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l0a = s0a.take();
s0a = Some(rt.intern("com.typesafe.config.impl.SimpleConfigList"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(Obj::class("com/typesafe/config/ConfigValue"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "asSubclass", "(Ljava/lang/Class;)Ljava/lang/Class;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
pc = 98; continue 'run;
}
88 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/ExceptionInInitializerError")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.invoke(Call::Special, "java/lang/ExceptionInInitializerError", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
98 => {
s0a = l0a.clone();
s1i = 2i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(Obj::class("com/typesafe/config/ConfigOrigin"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(Obj::class("java/util/Map"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.put_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_OBJECT_CONSTRUCTOR", Value::R(s0a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_OBJECT_CONSTRUCTOR", "Ljava/lang/reflect/Constructor;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l1a.clone();
s1i = 2i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(Obj::class("com/typesafe/config/ConfigOrigin"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(Obj::class("java/util/List"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.put_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_LIST_CONSTRUCTOR", Value::R(s0a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.get_static("org/spongepowered/configurate/hocon/HoconConfigurationLoader", "CONFIG_LIST_CONSTRUCTOR", "Ljava/lang/reflect/Constructor;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 167; continue 'run;
}
157 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/ExceptionInInitializerError")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.invoke(Call::Special, "java/lang/ExceptionInInitializerError", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
167 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassNotFoundException") { s0a = Some(thrown.0); pc = 88; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 157; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/hocon/HoconConfigurationLoader",
    super_name: "org/spongepowered/configurate/loader/AbstractConfigurationLoader",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "builder", descriptor: "()Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkCanWrite", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadInternal", descriptor: "(Lorg/spongepowered/configurate/CommentedConfigurationNode;Ljava/io/BufferedReader;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readConfigValue", descriptor: "(Lcom/typesafe/config/ConfigValue;Lorg/spongepowered/configurate/CommentedConfigurationNode;)V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saveInternal", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/io/Writer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromValue", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newConfigObject", descriptor: "(Ljava/util/Map;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Map<Ljava/lang/String;Lcom/typesafe/config/ConfigValue;>;)Lcom/typesafe/config/ConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "newConfigList", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<Lcom/typesafe/config/ConfigValue;>;)Lcom/typesafe/config/ConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/CommentedConfigurationNode;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadInternal", descriptor: "(Lorg/spongepowered/configurate/ScopedConfigurationNode;Ljava/io/BufferedReader;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readConfigValue$0", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "()Lcom/typesafe/config/ConfigRenderOptions;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder;Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader$1;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "()Ljava/util/Set;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NATIVE_TYPES", descriptor: "Ljava/util/Set;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Set<Ljava/lang/Class<*>;>;"), annotations: &[] } }, FieldInfo { name: "DEFAULT_RENDER_OPTIONS", descriptor: "Lcom/typesafe/config/ConfigRenderOptions;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CONFIGURATE_ORIGIN", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "render", descriptor: "Lcom/typesafe/config/ConfigRenderOptions;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "CONFIG_OBJECT_CONSTRUCTOR", descriptor: "Ljava/lang/reflect/Constructor;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/lang/reflect/Constructor<+Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] } }, FieldInfo { name: "CONFIG_LIST_CONSTRUCTOR", descriptor: "Ljava/lang/reflect/Constructor;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/lang/reflect/Constructor<+Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader<Lorg/spongepowered/configurate/CommentedConfigurationNode;>;"), annotations: &[] },
    record: &[],
};
