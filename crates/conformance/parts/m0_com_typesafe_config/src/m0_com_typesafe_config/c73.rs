#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigImpl$ClasspathNameSource")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c63::m0, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigImpl$FileNameSource")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c69::m0, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/io/File", "getPath", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultEmptyList", "Lcom/typesafe/config/impl/SimpleConfigList;")?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultEmptyObject", "Lcom/typesafe/config/impl/SimpleConfigObject;")?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m38, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m10, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2a = rt.get_static("com/typesafe/config/impl/FromMapMode", "KEYS_ARE_KEYS", "Lcom/typesafe/config/impl/FromMapMode;")?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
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
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("origin not supposed to be null"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 38; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 34; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNull")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c89::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultNullValue", "Lcom/typesafe/config/impl/ConfigNull;")?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigValue"));
if s0i == 0 { pc = 50; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Boolean"));
if s0i == 0 { pc = 98; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 80; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/Boolean")?;
s3i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s3a.clone())])?.i();
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
80 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 94; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultTrueValue", "Lcom/typesafe/config/impl/ConfigBoolean;")?.r();
return Ok(Value::R(s0a.clone()));
}
94 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultFalseValue", "Lcom/typesafe/config/impl/ConfigBoolean;")?.r();
return Ok(Value::R(s0a.clone()));
}
98 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 118; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Quoted")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/String")?;
rt.enter(crate::m0_com_typesafe_config::c95::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
118 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 210; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Double"));
if s0i == 0 { pc = 149; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigDouble")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/Double")?;
s3d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s3a.clone())])?.d();
s4a = None;
rt.enter(crate::m0_com_typesafe_config::c60::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::D(s3d), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
149 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Integer"));
if s0i == 0 { pc = 173; continue 'run; }
pc = 156; continue 'run;
}
156 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigInt")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/Integer")?;
s3i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s3a.clone())])?.i();
s4a = None;
rt.enter(crate::m0_com_typesafe_config::c76::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
173 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Long"));
if s0i == 0 { pc = 197; continue 'run; }
pc = 180; continue 'run;
}
180 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigLong")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/Long")?;
s3j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s3a.clone())])?.j();
s4a = None;
rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
197 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Number")?;
s1d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s1a.clone())])?.d();
s2a = None;
s0a = rt.init("com/typesafe/config/impl/ConfigNumber").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c90::m11, &[Value::R(s0a.clone()), Value::D(s1d), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
210 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/time/Duration"));
if s0i == 0 { pc = 234; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigLong")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "java/time/Duration")?;
s3j = rt.invoke(Call::Virtual, "java/time/Duration", "toMillis", "()J", &[Value::R(s3a.clone())])?.j();
s4a = None;
rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
234 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i == 0 { pc = 406; continue 'run; }
pc = 241; continue 'run;
}
241 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 258; continue 'run; }
pc = 253; continue 'run;
}
253 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m9, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
258 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/FromMapMode", "KEYS_ARE_KEYS", "Lcom/typesafe/config/impl/FromMapMode;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 397; continue 'run; }
pc = 265; continue 'run;
}
265 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 289; continue 'run;
}
289 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 387; continue 'run; }
pc = 299; continue 'run;
}
299 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i != 0 { pc = 356; continue 'run; }
pc = 328; continue 'run;
}
328 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("bug in method caller: not valid to create ConfigObject from map with non-String key: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
356 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l7a = s0a.take();
s0a = l3a.clone();
s1a = l6a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 289; continue 'run;
}
387 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
397 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/Map")?;
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
406 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Iterable"));
if s0i == 0 { pc = 492; continue 'run; }
pc = 413; continue 'run;
}
413 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Iterable")?;
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 437; continue 'run; }
pc = 432; continue 'run;
}
432 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m8, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
437 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
pc = 446; continue 'run;
}
446 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 481; continue 'run; }
pc = 455; continue 'run;
}
455 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 446; continue 'run;
}
481 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
492 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigMemorySize"));
if s0i == 0 { pc = 516; continue 'run; }
pc = 499; continue 'run;
}
499 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigLong")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.check_cast(s3a.take(), "com/typesafe/config/ConfigMemorySize")?;
s3j = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigMemorySize", "toBytes", "()J", &[Value::R(s3a.clone())])?.j();
s4a = None;
rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
516 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("bug in method caller: not valid to create ConfigValue from: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("com/typesafe/config/impl/ConfigImpl$DefaultIncluderHolder", "defaultIncluder", "Lcom/typesafe/config/ConfigIncluder;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
4 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m7, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ExceptionInInitializerError") { s0a = Some(thrown.0); pc = 4; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("env variables"));
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m36, &[Value::R(s0a.clone())]))?.r();
s1a = rt.invoke(Call::Static, "java/lang/System", "getenv", "()Ljava/util/Map;", &[])?.r();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("com/typesafe/config/impl/ConfigImpl$EnvVariablesHolder", "envVariables", "Lcom/typesafe/config/impl/AbstractConfigObject;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
4 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m7, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ExceptionInInitializerError") { s0a = Some(thrown.0); pc = 4; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = match rt.init("com/typesafe/config/impl/ConfigImpl$DebugHolder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c65::m2, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
4 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m7, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ExceptionInInitializerError") { s0a = Some(thrown.0); pc = 4; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = match rt.init("com/typesafe/config/impl/ConfigImpl$DebugHolder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c65::m3, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
4 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m7, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ExceptionInInitializerError") { s0a = Some(thrown.0); pc = 4; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("java/lang/System", "err", "Ljava/io/PrintStream;")?.r();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i <= 0 { pc = 18; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("java/lang/System", "err", "Ljava/io/PrintStream;")?.r();
s1a = Some(rt.intern("  "));
rt.invoke(Call::Virtual, "java/io/PrintStream", "print", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l0i = l0i.wrapping_add(-1i32);
pc = 0; continue 'run;
}
18 => {
s0a = rt.get_static("java/lang/System", "err", "Ljava/io/PrintStream;")?.r();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" has not been resolved, you need to call Config#resolve(), see API docs for Config#resolve()"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigException$NotResolved", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$NotResolved")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m20, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("hardcoded value"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultTrueValue", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultFalseValue", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/ConfigNull")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
rt.enter(crate::m0_com_typesafe_config::c89::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultNullValue", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
s3a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultEmptyList", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/typesafe/config/impl/ConfigImpl", "defaultValueOrigin", "Lcom/typesafe/config/ConfigOrigin;")?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m38, &[Value::R(s0a.clone())]))?.r();
rt.put_static("com/typesafe/config/impl/ConfigImpl", "defaultEmptyObject", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigImpl",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeCachedConfig", descriptor: "(Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/util/concurrent/Callable;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/ClassLoader;Ljava/lang/String;Ljava/util/concurrent/Callable<Lcom/typesafe/config/Config;>;)Lcom/typesafe/config/Config;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/Class;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseResourcesAnySyntax", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseFileAnySyntax", descriptor: "(Ljava/io/File;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyObject", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyConfig", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyList", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyObject", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOrigin", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAnyRef", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromPathMap", descriptor: "(Ljava/util/Map;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/String;+Ljava/lang/Object;>;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromAnyRef", descriptor: "(Ljava/lang/Object;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/impl/FromMapMode;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultIncluder", descriptor: "()Lcom/typesafe/config/ConfigIncluder;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSystemProperties", descriptor: "()Ljava/util/Properties;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadSystemProperties", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "systemPropertiesAsConfigObject", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "systemPropertiesAsConfig", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reloadSystemPropertiesConfig", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadEnvVariables", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "envVariablesAsConfigObject", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "envVariablesAsConfig", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reloadEnvVariablesConfig", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadEnvVariablesOverrides", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "envVariablesOverridesAsConfigObject", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "envVariablesOverridesAsConfig", descriptor: "()Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reloadEnvVariablesOverridesConfig", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReference", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unresolvedReference", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReferenceUnresolved", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "traceLoadsEnabled", descriptor: "()Z", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "traceSubstitutionsEnabled", descriptor: "()Z", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trace", descriptor: "(Ljava/lang/String;)V", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trace", descriptor: "(ILjava/lang/String;)V", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "improveNotResolved", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/ConfigException$NotResolved;)Lcom/typesafe/config/ConfigException$NotResolved;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newSimpleOrigin", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newFileOrigin", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newURLOrigin", descriptor: "(Ljava/net/URL;)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Ljava/lang/ClassLoader;)Lcom/typesafe/config/Config;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ENV_VAR_OVERRIDE_PREFIX", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("CONFIG_FORCE_")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultValueOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultTrueValue", descriptor: "Lcom/typesafe/config/impl/ConfigBoolean;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultFalseValue", descriptor: "Lcom/typesafe/config/impl/ConfigBoolean;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultNullValue", descriptor: "Lcom/typesafe/config/impl/ConfigNull;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultEmptyList", descriptor: "Lcom/typesafe/config/impl/SimpleConfigList;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "defaultEmptyObject", descriptor: "Lcom/typesafe/config/impl/SimpleConfigObject;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
