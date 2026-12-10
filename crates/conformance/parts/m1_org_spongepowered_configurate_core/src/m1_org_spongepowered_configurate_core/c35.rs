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
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "source", "()Ljava/util/concurrent/Callable;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "source", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "sink", "()Ljava/util/concurrent/Callable;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "sink", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "headerMode", "()Lorg/spongepowered/configurate/loader/HeaderMode;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "headerMode", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m4, &[Value::R(s1a.clone())]))?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "commentHandlers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder", "defaultOptions", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "defaultOptions", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "commentHandlers", "Ljava/util/List;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/loader/CommentHandler")?;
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
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "source", "Ljava/util/concurrent/Callable;", &s0a)?.r();
if s0a.is_some() { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("org/spongepowered/configurate/loader/ParsingException")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4a = Some(rt.intern(""));
s5a = Some(rt.intern("No source present to read from!"));
s6a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c45::m2, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "source", "Ljava/util/concurrent/Callable;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/concurrent/Callable", "call", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/io/BufferedReader") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "headerMode", "Lorg/spongepowered/configurate/loader/HeaderMode;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("org/spongepowered/configurate/loader/HeaderMode", "PRESERVE", "Lorg/spongepowered/configurate/loader/HeaderMode;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "headerMode", "Lorg/spongepowered/configurate/loader/HeaderMode;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("org/spongepowered/configurate/loader/HeaderMode", "NONE", "Lorg/spongepowered/configurate/loader/HeaderMode;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 81; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "commentHandlers", "Ljava/util/List;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.init("org/spongepowered/configurate/loader/CommentHandlers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 81; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l3a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i <= 0 { pc = 81; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "(Ljava/lang/String;)Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l1a = s0a.take();
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "createNode", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/ScopedConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "loadInternal", "(Lorg/spongepowered/configurate/ScopedConfigurationNode;Ljava/io/BufferedReader;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l3a.clone();
l4a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 107; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0a = l2a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedReader", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 107; continue 'run;
}
107 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
110 => {
l3a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 130; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l2a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedReader", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 130; continue 'run;
}
122 => {
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
match rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 130; continue 'run;
}
130 => {
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741827; continue 'run; }
}
132 => {
l2a = s0a.take();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
135 => {
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "createNode", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ScopedConfigurationNode")?;
return Ok(Value::R(s0a.clone()));
}
145 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/loader/ParsingException")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = None;
s6a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c45::m2, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
162 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/loader/ParsingException")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = Some(rt.intern("Unknown error occurred while loading"));
s6a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c45::m2, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/loader/ParsingException") { s0a = Some(thrown.0); pc = 132; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/FileNotFoundException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/nio/file/NoSuchFileException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 145; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 162; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 110; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/loader/ParsingException") { s0a = Some(thrown.0); pc = 132; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/FileNotFoundException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/nio/file/NoSuchFileException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 145; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 162; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 122; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/loader/ParsingException") { s0a = Some(thrown.0); pc = 132; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/FileNotFoundException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/nio/file/NoSuchFileException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 145; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 162; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/loader/ParsingException") { s0a = Some(thrown.0); pc = 132; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/FileNotFoundException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/nio/file/NoSuchFileException") { s0a = Some(thrown.0); pc = 135; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 145; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 162; continue 'run; } return Err(thrown); }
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "sink", "Ljava/util/concurrent/Callable;", &s0a)?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("org/spongepowered/configurate/ConfigurateException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = Some(rt.intern("No sink present to write to!"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c14::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "checkCanWrite", "(Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "sink", "Ljava/util/concurrent/Callable;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/concurrent/Callable", "call", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/io/Writer") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "writeHeaderInternal", "(Ljava/io/Writer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "headerMode", "Lorg/spongepowered/configurate/loader/HeaderMode;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("org/spongepowered/configurate/loader/HeaderMode", "NONE", "Lorg/spongepowered/configurate/loader/HeaderMode;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 136; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 136; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l3a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 136; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "defaultCommentHandler", "()Lorg/spongepowered/configurate/loader/CommentHandler;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "CONFIGURATE_LINE_PATTERN", "Ljava/util/regex/Pattern;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l3a.clone();
s1a = match rt.invoke(Call::Virtual, "java/util/regex/Pattern", "splitAsStream", "(Ljava/lang/CharSequence;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/CommentHandler", "toComment", "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/stream/Stream", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
pc = 95; continue 'run;
}
95 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 129; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = l2a.clone();
s1a = l4a.clone();
s1a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "java/lang/String") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l2a.clone();
s1a = match rt.get_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "SYSTEM_LINE_SEPARATOR", "Ljava/lang/String;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 95; continue 'run;
}
129 => {
s0a = l2a.clone();
s1a = match rt.get_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "SYSTEM_LINE_SEPARATOR", "Ljava/lang/String;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 136; continue 'run;
}
136 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "saveInternal", "(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/io/Writer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l2a.clone();
if s0a.is_none() { pc = 175; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0a = l2a.clone();
match rt.invoke(Call::Virtual, "java/io/Writer", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 175; continue 'run;
}
153 => {
l3a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 173; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = l2a.clone();
match rt.invoke(Call::Virtual, "java/io/Writer", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 173; continue 'run;
}
165 => {
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
match rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 173; continue 'run;
}
173 => {
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
175 => {
pc = 192; continue 'run;
}
178 => {
l2a = s0a.take();
s0a = l2a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
181 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/ConfigurateException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c14::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
192 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/ConfigurateException") { s0a = Some(thrown.0); pc = 178; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 181; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 153; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/ConfigurateException") { s0a = Some(thrown.0); pc = 178; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 181; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 165; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/ConfigurateException") { s0a = Some(thrown.0); pc = 178; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 181; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "defaultOptions", "Lorg/spongepowered/configurate/ConfigurationOptions;", &s0a)?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/loader/AbstractConfigurationLoader", "load", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "CONFIGURATE_LINE_PATTERN", Value::R(s0a.clone()))?;
s0a = rt.invoke(Call::Static, "java/lang/System", "lineSeparator", "()Ljava/lang/String;", &[])?.r();
rt.put_static("org/spongepowered/configurate/loader/AbstractConfigurationLoader", "SYSTEM_LINE_SEPARATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/AbstractConfigurationLoader",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/loader/ConfigurationLoader"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder;[Lorg/spongepowered/configurate/loader/CommentHandler;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Lorg/spongepowered/configurate/loader/AbstractConfigurationLoader$Builder<**>;[Lorg/spongepowered/configurate/loader/CommentHandler;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultCommentHandler", descriptor: "()Lorg/spongepowered/configurate/loader/CommentHandler;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadToReference", descriptor: "()Lorg/spongepowered/configurate/reference/ConfigurationReference;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lorg/spongepowered/configurate/reference/ConfigurationReference<TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lorg/spongepowered/configurate/ConfigurationOptions;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "loadInternal", descriptor: "(Lorg/spongepowered/configurate/ScopedConfigurationNode;Ljava/io/BufferedReader;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(TN;Ljava/io/BufferedReader;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "save", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkCanWrite", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeHeaderInternal", descriptor: "(Ljava/io/Writer;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "saveInternal", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Ljava/io/Writer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultOptions", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canLoad", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canSave", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CONFIGURATE_LINE_SEPARATOR", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("\n")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CONFIGURATE_LINE_PATTERN", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SYSTEM_LINE_SEPARATOR", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1c, signature: None, annotations: &[] } }, FieldInfo { name: "source", descriptor: "Ljava/util/concurrent/Callable;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: Some("Ljava/util/concurrent/Callable<Ljava/io/BufferedReader;>;"), annotations: &[] } }, FieldInfo { name: "sink", descriptor: "Ljava/util/concurrent/Callable;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: Some("Ljava/util/concurrent/Callable<Ljava/io/BufferedWriter;>;"), annotations: &[] } }, FieldInfo { name: "commentHandlers", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/loader/CommentHandler;>;"), annotations: &[] } }, FieldInfo { name: "headerMode", descriptor: "Lorg/spongepowered/configurate/loader/HeaderMode;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "defaultOptions", descriptor: "Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/loader/ConfigurationLoader<TN;>;"), annotations: &[] },
    record: &[],
};
