#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Integer"));
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "UNALLOCATED_IDX", "Ljava/lang/Object;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
pc = 19; continue 'run;
}
18 => {
s0i = 0i32;
pc = 19; continue 'run;
}
19 => {
return Ok(Value::I(s0i));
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/ListConfigValue", "values", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/ListConfigValue", "holder", &s0a, Value::R(s1a.clone()))?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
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
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/ListConfigValue", "values", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/ListConfigValue", "holder", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_none() { pc = 55; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1i = 0i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l3a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 55; continue 'run;
}
55 => {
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
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = s0a.clone(); 
l2a = s1a.take();
s0a = match rt.new_object("java/util/ArrayList") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
match rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 31; continue 'run;
}
31 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 68; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 31; continue 'run;
}
68 => {
s0a = l3a.clone();
s1a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
72 => {
l6a = s0a.take();
s0a = l2a.clone();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 72; continue 'run; }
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
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = s0a.clone(); 
l2a = s1a.take();
s0a = match rt.new_object("java/util/ArrayList") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
match rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 31; continue 'run;
}
31 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 68; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 31; continue 'run;
}
68 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
75 => {
l6a = s0a.take();
s0a = l2a.clone();
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 75; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i != 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singleton", "(Ljava/lang/Object;)Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l2a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 42; continue 'run;
}
42 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 66; continue 'run;
}
66 => {
pc = 42; continue 'run;
}
69 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "holder", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s0a)?.r();
s1i = l4i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "createNode", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l7a = s0a.take();
s0a = l3a.clone();
s1i = l4i;
s2a = l7a.clone();
rt.invoke(Call::Interface, "java/util/List", "add", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0a = l7a.clone();
s1i = 1i32;
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i))?;
s0a = l7a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4i = l4i.wrapping_add(1i32);
pc = 42; continue 'run;
}
113 => {
s0a = l0a.clone();
s1a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "VALUES_HANDLE", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s2a = l0a.clone();
s3a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "getAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/List")?;
rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s3i: i32 = 0i32;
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
s3i = 0i32;
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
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
s3i = 1i32;
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "UNALLOCATED_IDX", "Ljava/lang/Object;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 57; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 55; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l2a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "lastIndexOf", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", &s0a, Value::R(s1a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "VALUES_HANDLE", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s1a = l0a.clone();
s2a = l4a.clone();
s3a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s3i = l3i;
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m9, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l4a = s0a.take();
pc = 3; continue 'run;
}
3 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = s0a.clone(); 
l6a = s1a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 90; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l1i;
if s0i < 0 { pc = 150; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l1i;
s1a = l5a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i >= s1i { pc = 150; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l5a.clone();
s1i = l1i;
s0a = match rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
s0i = l1i;
l7i = s0i;
pc = 50; continue 'run;
}
50 => {
s0i = l7i;
s1a = l5a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i >= s1i { pc = 87; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l5a.clone();
s1i = l7i;
s0a = match rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1i = l1i;
s1a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "key", &s0a, Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l7i = l7i.wrapping_add(1i32);
pc = 50; continue 'run;
}
87 => {
pc = 150; continue 'run;
}
90 => {
s0i = l1i;
if s0i < 0 { pc = 141; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0i = l1i;
s1a = l5a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i >= s1i { pc = 141; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0i = l3i;
if s0i == 0 { pc = 124; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = l5a.clone();
s1i = l1i;
s0a = match rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
124 => {
s0a = l5a.clone();
s1i = l1i;
s2a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l4a = s0a.take();
pc = 150; continue 'run;
}
141 => {
s0a = l5a.clone();
s1i = l1i;
s2a = l2a.clone();
match rt.invoke(Call::Interface, "java/util/List", "add", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 150; continue 'run;
}
150 => {
s0a = l6a.clone();
pc = 164; continue 'run;
}
156 => {
l8a = s0a.take();
s0a = l6a.clone();
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
164 => {
s0a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "VALUES_HANDLE", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s1a = l0a.clone();
s2a = l5a.clone();
s3a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "compareAndSet", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
if s0i == 0 { pc = 3; continue 'run; }
pc = 178; continue 'run;
}
178 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 156; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 156; continue 'run; }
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "INTEGER", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "tryDeserialize", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
if s0i >= 0 { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = s0a.clone(); 
l4a = s1a.take();
s0a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l3a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i < s1i { pc = 52; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = None;
s1a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l3a.clone();
s1a = l2a.clone();
s1i = match rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = match rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
69 => {
l5a = s0a.take();
s0a = l4a.clone();
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 69; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 69; continue 'run; }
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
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
s0a = rt.new_object("org/spongepowered/configurate/ListConfigValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = s0a.clone(); 
l5a = s1a.take();
s0a = match rt.new_object("java/util/ArrayList") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l4a.clone();
s2i = match rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
match rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
pc = 45; continue 'run;
}
45 => {
s0a = l6a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 83; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l6a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l7a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s2a = l1a.clone();
s1a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 45; continue 'run;
}
83 => {
s0a = l5a.clone();
pc = 97; continue 'run;
}
89 => {
l8a = s0a.take();
s0a = l5a.clone();
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
97 => {
s0a = l2a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/ListConfigValue", "values", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 89; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = s0a.clone(); 
l2a = s1a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 11; continue 'run;
}
11 => {
s0a = l3a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/AbstractConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
s0a = l4a.clone();
s1i = 0i32;
match rt.put_field("org/spongepowered/configurate/AbstractConfigurationNode", "attached", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l4a.clone();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "parent", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1a = match rt.get_field("org/spongepowered/configurate/ListConfigValue", "holder", "Lorg/spongepowered/configurate/AbstractConfigurationNode;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l4a.clone();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/AbstractConfigurationNode", "clear", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 57; continue 'run;
}
57 => {
pc = 11; continue 'run;
}
60 => {
s0a = l2a.clone();
pc = 72; continue 'run;
}
65 => {
l5a = s0a.take();
s0a = l2a.clone();
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
72 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 65; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/ListConfigValue", "VALUES_HANDLE", "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;")?.r();
s1a = l0a.clone();
s2a = rt.new_object("java/util/ArrayList")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "getAndSet", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c23::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ListConfigValue"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ListConfigValue")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s0a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("ListConfigValue{values="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/ListConfigValue", "values", "Ljava/util/List;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 125i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ListConfigValue", "copy", "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ListConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("org/spongepowered/configurate/ListConfigValue"));
s1a = Some(Obj::class("java/util/List"));
s2a = Some(rt.intern("values"));
s0a = rt.invoke(Call::Static, "java/util/concurrent/atomic/AtomicReferenceFieldUpdater", "newUpdater", "(Ljava/lang/Class;Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/ListConfigValue", "VALUES_HANDLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/ListConfigValue$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c22::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/ListConfigValue", "UNALLOCATED_IDX", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ListConfigValue",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ConfigValue"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "likelyListKey", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TA;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TA;Ljava/lang/Object;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/List<TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putChild", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "putChildIfAbsent", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "putChildInternal", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/Object;TA;Z)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "putChildInternal", descriptor: "(ILorg/spongepowered/configurate/AbstractConfigurationNode;Z)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(ITA;Z)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "child", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterateChildren", descriptor: "()Ljava/lang/Iterable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/lang/Iterable<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ListConfigValue;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TA;)Lorg/spongepowered/configurate/ListConfigValue<TN;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "detachNodes", descriptor: "(Ljava/util/List;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/List<+Lorg/spongepowered/configurate/AbstractConfigurationNode<**>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ConfigValue;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "VALUES_HANDLE", descriptor: "Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/util/concurrent/atomic/AtomicReferenceFieldUpdater<Lorg/spongepowered/configurate/ListConfigValue;Ljava/util/List;>;"), annotations: &[] } }, FieldInfo { name: "UNALLOCATED_IDX", descriptor: "Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "holder", descriptor: "Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TA;"), annotations: &[] } }, FieldInfo { name: "values", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x40, signature: Some("Ljava/util/List<TA;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;A:Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TA;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigValue<TN;TA;>;"), annotations: &[] },
    record: &[],
};
