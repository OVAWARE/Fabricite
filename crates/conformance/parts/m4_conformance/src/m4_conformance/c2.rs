#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("java/lang/System", "out", "Ljava/io/PrintStream;")?.r();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("a = 1\nb { c = hi }"));
s0a = match rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c18::m59, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = Some(rt.intern("a"));
s0i = match rt.invoke(Call::Interface, "com/typesafe/config/Config", "getInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = match rt.new_object("java/io/StringReader") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = s1a.clone(); 
s3a = Some(rt.intern("x = [1, 2]"));
match rt.invoke(Call::Special, "java/io/StringReader", "<init>", "(Ljava/lang/String;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = match rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c18::m36, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = Some(rt.intern("x"));
s1a = match rt.invoke(Call::Interface, "com/typesafe/config/Config", "getIntList", "(Ljava/lang/String;)Ljava/util/List;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(::calcite_conformance_m2_org_spongepowered_configurate_hocon::m2_org_spongepowered_configurate_hocon::c2::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = Some(rt.intern("q = 5"));
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "buildAndLoadString", "(Ljava/lang/String;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3i = 1i32;
s3a = match rt.new_ref_array("java/lang/Object", s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s4a = s3a.clone(); 
s5i = 0i32;
s6a = Some(rt.intern("q"));
match rt.array_store(&s4a, s5i, Value::R(s6a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getInt", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3a = Some(rt.intern("b { c = hi }"));
s3a = match rt.init("com/typesafe/config/ConfigFactory").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c18::m59, &[Value::R(s3a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = match rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = match rt.init("com/typesafe/config/ConfigRenderOptions").and_then(|()| rt.enter(::calcite_conformance_m0_com_typesafe_config::m0_com_typesafe_config::c33::m2, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = match rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "render", "(Lcom/typesafe/config/ConfigRenderOptions;)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.concat("hocon \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = Some(Obj::class("conf/ConfigConformance$Settings"));
s0a = match rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l0a = s0a.take();
s0a = l0a.clone();
s0a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l0a.clone();
s2a = Some(Obj::class("org/spongepowered/configurate/objectmapping/ConfigSerializable"));
s1i = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2a = Some(Obj::class("conf/ConfigConformance$Settings"));
s2a = match rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = match rt.array_length(&s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = Some(Obj::class("conf/ConfigConformance$Settings"));
s3a = match rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotations", "()[Ljava/lang/annotation/Annotation;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4i = 0i32;
s3a = match rt.array_load(&s3a, s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = match rt.invoke(Call::Interface, "java/lang/annotation/Annotation", "annotationType", "()Ljava/lang/Class;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = l0a.clone();
s5a = Some(Obj::class("org/spongepowered/configurate/objectmapping/ConfigSerializable"));
s4a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s4a.is_none() { pc = 144; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s4i = 1i32;
pc = 145; continue 'run;
}
144 => {
s4i = 0i32;
pc = 145; continue 'run;
}
145 => {
s5a = l0a.clone();
s5a = match rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s5a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.concat("config annotated \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'Z', Value::I(s4i)), (b'L', Value::R(s5a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = Some(Obj::class("conf/ConfigConformance$Settings"));
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/ConfigSerializable"));
s0i = match rt.invoke(Call::Virtual, "java/lang/Class", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = match rt.init("org/spongepowered/configurate/serialize/TypeSerializerCollection").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c158::m10, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = Some(Obj::class("conf/ConfigConformance$Settings"));
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/Class;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s1a.is_none() { pc = 184; continue 'run; }
pc = 180; continue 'run;
}
180 => {
s1i = 1i32;
pc = 185; continue 'run;
}
184 => {
s1i = 0i32;
pc = 185; continue 'run;
}
185 => {
s2a = match rt.init("org/spongepowered/configurate/serialize/TypeSerializerCollection").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c158::m10, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = Some(Obj::class("java/lang/String"));
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/Class;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s2a.is_none() { pc = 200; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s2i = 1i32;
pc = 201; continue 'run;
}
200 => {
s2i = 0i32;
pc = 201; continue 'run;
}
201 => {
s3a = match rt.init("org/spongepowered/configurate/serialize/TypeSerializerCollection").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c158::m10, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = Some(Obj::class("java/lang/Integer"));
s3a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/Class;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s3a.is_none() { pc = 216; continue 'run; }
pc = 212; continue 'run;
}
212 => {
s3i = 1i32;
pc = 217; continue 'run;
}
216 => {
s3i = 0i32;
pc = 217; continue 'run;
}
217 => {
s4a = match rt.init("org/spongepowered/configurate/objectmapping/ObjectMapper").and_then(|()| rt.enter(::calcite_conformance_m1_org_spongepowered_configurate_core::m1_org_spongepowered_configurate_core::c63::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s5a = Some(Obj::class("conf/ConfigConformance$Settings"));
s4a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory", "get", "(Ljava/lang/Class;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper", "mappedType", "()Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.concat("config probe \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'L', Value::R(s4a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 259; continue 'run;
}
246 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("config probe failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())]))?;
pc = 259; continue 'run;
}
259 => {
s0a = match rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(::calcite_conformance_m2_org_spongepowered_configurate_hocon::m2_org_spongepowered_configurate_hocon::c2::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "build", "()Lorg/spongepowered/configurate/hocon/HoconConfigurationLoader;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader", "createNode", "()Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/CommentedConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l0a = s0a.take();
s0a = match rt.new_object("conf/ConfigConformance$Settings") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.enter(crate::m4_conformance::c1::m0, &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("conf/ConfigConformance$Settings"));
s2a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/CommentedConfigurationNode", "set", "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(::calcite_conformance_m2_org_spongepowered_configurate_hocon::m2_org_spongepowered_configurate_hocon::c2::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "buildAndSaveString", "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = Some(rt.intern("\n"));
s2a = Some(rt.intern("|"));
s0a = match rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("config written \u{1}", &[], &[(b'L', Value::R(s0a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.init("org/spongepowered/configurate/hocon/HoconConfigurationLoader").and_then(|()| rt.enter(::calcite_conformance_m2_org_spongepowered_configurate_hocon::m2_org_spongepowered_configurate_hocon::c2::m0, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("greeting = \"Hi there\"\nmax-players = 50\nworlds = [a, b, c]\nlimits { homes = 7 }\n"));
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/hocon/HoconConfigurationLoader$Builder", "buildAndLoadString", "(Ljava/lang/String;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = Some(Obj::class("conf/ConfigConformance$Settings"));
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "get", "(Ljava/lang/Class;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "conf/ConfigConformance$Settings") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l4a = s0a.take();
s0a = l4a.clone();
s0a = match rt.get_field("conf/ConfigConformance$Settings", "greeting", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l4a.clone();
s1i = match rt.get_field("conf/ConfigConformance$Settings", "maxPlayers", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2a = l4a.clone();
s2i = match rt.get_field("conf/ConfigConformance$Settings", "enabled", "Z", &s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s3a = l4a.clone();
s3a = match rt.get_field("conf/ConfigConformance$Settings", "worlds", "Ljava/util/List;", &s3a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = l4a.clone();
s4a = match rt.get_field("conf/ConfigConformance$Settings", "costs", "Ljava/util/Map;", &s4a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s5a = l4a.clone();
s5a = match rt.get_field("conf/ConfigConformance$Settings", "limits", "Lconf/ConfigConformance$Limits;", &s5a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s5i = match rt.get_field("conf/ConfigConformance$Limits", "homes", "I", &s5a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s6a = l4a.clone();
s6a = match rt.get_field("conf/ConfigConformance$Settings", "limits", "Lconf/ConfigConformance$Limits;", &s6a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s6d = match rt.get_field("conf/ConfigConformance$Limits", "cooldown", "D", &s6a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.d();
s0a = match rt.concat("config read \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'I', Value::I(s5i)), (b'D', Value::D(s6d))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l3a.clone();
s1i = 2i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(rt.intern("limits"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(rt.intern("homes"));
match rt.array_store(&s2a, s3i, Value::R(s4a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getInt", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1a = l3a.clone();
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("missing"));
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "virtual", "()Z", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2a = l3a.clone();
s3i = 1i32;
s3a = match rt.new_ref_array("java/lang/Object", s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s4a = s3a.clone(); 
s5i = 0i32;
s6a = Some(rt.intern("worlds"));
match rt.array_store(&s4a, s5i, Value::R(s6a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenList", "()Ljava/util/List;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s3a = l3a.clone();
s4i = 1i32;
s4a = match rt.new_ref_array("java/lang/Object", s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s5a = s4a.clone(); 
s6i = 0i32;
s7a = Some(rt.intern("greeting"));
match rt.array_store(&s5a, s6i, Value::R(s7a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "node", "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getString", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("config node \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 510; continue 'run;
}
497 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("config failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m1, &[Value::R(s0a.clone())]))?;
pc = 510; continue 'run;
}
510 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 246; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 497; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/ConfigConformance",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "out", descriptor: "(Ljava/lang/Object;)V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
