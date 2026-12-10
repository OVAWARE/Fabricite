#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/Properties")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/Properties", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "java/util/Properties", "load", "(Ljava/io/Reader;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 46i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l1i = s0i;
s0i = l1i;
if s0i >= 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 46i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l1i = s0i;
s0i = l1i;
if s0i >= 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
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
let mut l3a: Ref = None;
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
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m2, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m3, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = None;
rt.enter(crate::m0_com_typesafe_config::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 47; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m2, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m3, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
pc = 20; continue 'run;
}
47 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/Properties", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m7, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 1i32;
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 75; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m4, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 75; continue 'run;
}
75 => {
pc = 15; continue 'run;
}
78 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 96; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i != 0 { pc = 67; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Map has a non-string as a key, expecting a path expression as a String"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
67 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s0a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 20; continue 'run;
}
96 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 0i32;
s0a = rt.init("com/typesafe/config/impl/PropertiesParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c125::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 96; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l6a = s0a.take();
s0a = l4a.clone();
s1a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 69; continue 'run;
}
69 => {
s0a = l7a.clone();
if s0a.is_none() { pc = 93; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l3a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 69; continue 'run;
}
93 => {
pc = 30; continue 'run;
}
96 => {
s0i = l2i;
if s0i == 0 { pc = 112; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l4a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "removeAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 193; continue 'run;
}
112 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 121; continue 'run;
}
121 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 193; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l6a = s0a.take();
s0a = l3a.clone();
s1a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 190; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("In the map, path '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' occurs as both the parent object of a value and as a value. Because Map has no defined ordering, this is a broken situation."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
190 => {
pc = 121; continue 'run;
}
193 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 219; continue 'run;
}
219 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 265; continue 'run; }
pc = 229; continue 'run;
}
229 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l8a = s0a.take();
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l9a = s0a.take();
s0a = l6a.clone();
s1a = l8a.clone();
s2a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 219; continue 'run;
}
265 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 274; continue 'run;
}
274 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 417; continue 'run; }
pc = 284; continue 'run;
}
284 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l8a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 323; continue 'run; }
pc = 308; continue 'run;
}
308 => {
s0a = l6a.clone();
s1a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
pc = 325; continue 'run;
}
323 => {
s0a = l5a.clone();
pc = 325; continue 'run;
}
325 => {
l10a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "last", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l1a.clone();
s1a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l12a = s0a.take();
s0i = l2i;
if s0i == 0 { pc = 380; continue 'run; }
pc = 348; continue 'run;
}
348 => {
s0a = l12a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 374; continue 'run; }
pc = 356; continue 'run;
}
356 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Quoted")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l12a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/String")?;
rt.enter(crate::m0_com_typesafe_config::c95::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l13a = s0a.take();
pc = 397; continue 'run;
}
374 => {
s0a = None;
l13a = s0a.take();
pc = 397; continue 'run;
}
380 => {
s0a = l1a.clone();
s1a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.get_static("com/typesafe/config/impl/FromMapMode", "KEYS_ARE_PATHS", "Lcom/typesafe/config/impl/FromMapMode;")?.r();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l13a = s0a.take();
pc = 397; continue 'run;
}
397 => {
s0a = l13a.clone();
if s0a.is_none() { pc = 414; continue 'run; }
pc = 402; continue 'run;
}
402 => {
s0a = l10a.clone();
s1a = l11a.clone();
s2a = l13a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 414; continue 'run;
}
414 => {
pc = 274; continue 'run;
}
417 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l7a = s0a.take();
s0a = l7a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l7a.clone();
s1a = rt.new_object("com/typesafe/config/impl/PropertiesParser$1")?;
s2a = s1a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c124::m0, &[Value::R(s2a.clone())])?;
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
pc = 456; continue 'run;
}
456 => {
s0a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 557; continue 'run; }
pc = 466; continue 'run;
}
466 => {
s0a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l9a = s0a.take();
s0a = l6a.clone();
s1a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
l10a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
if s0a.is_none() { pc = 519; continue 'run; }
pc = 504; continue 'run;
}
504 => {
s0a = l6a.clone();
s1a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
pc = 521; continue 'run;
}
519 => {
s0a = l5a.clone();
pc = 521; continue 'run;
}
521 => {
l12a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l10a.clone();
s4a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
s5i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c152::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?;
l13a = s0a.take();
s0a = l12a.clone();
s1a = l9a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "last", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l13a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 456; continue 'run;
}
557 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l5a.clone();
s4a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
s5i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c152::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/PropertiesParser",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/io/Reader;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastElement", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "exceptLastElement", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pathFromPropertyKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromProperties", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Properties;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromEntrySet", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Set;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Set<Ljava/util/Map$Entry<TK;TV;>;>;)Lcom/typesafe/config/impl/AbstractConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "getPathMap", descriptor: "(Ljava/util/Set;)Ljava/util/Map;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Set<Ljava/util/Map$Entry<TK;TV;>;>;)Ljava/util/Map<Lcom/typesafe/config/impl/Path;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromStringMap", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map<Ljava/lang/String;Ljava/lang/String;>;)Lcom/typesafe/config/impl/AbstractConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromPathMap", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map<**>;)Lcom/typesafe/config/impl/AbstractConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromPathMap", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map;Z)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/Map<Lcom/typesafe/config/impl/Path;Ljava/lang/Object;>;Z)Lcom/typesafe/config/impl/AbstractConfigObject;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
