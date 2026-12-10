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
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5i = args.get(5).map_or(0i32, |value| value.i());
    l6i = args.get(6).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c18::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null mapFactory"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "mapFactory", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
if s0a.is_some() { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null serializers"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "serializers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "shouldCopyDefaults", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l6i;
rt.put_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "implicitInitialization", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "mapFactory", "Lorg/spongepowered/configurate/util/MapFactory;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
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
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "serializers", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "shouldCopyDefaults", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "implicitInitialization", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("ConfigurationOptions{mapFactory="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "mapFactory", "Lorg/spongepowered/configurate/util/MapFactory;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", header="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", serializers="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "serializers", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", nativeTypes="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", shouldCopyDefaults="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "shouldCopyDefaults", "Z", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(", implicitInitialization="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "implicitInitialization", "Z", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/ConfigurationOptions"));
if s0i == 0 { pc = 139; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/ConfigurationOptions")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "mapFactory", "Lorg/spongepowered/configurate/util/MapFactory;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_some() { pc = 50; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 137; continue 'run; }
pc = 47; continue 'run;
}
47 => {
pc = 64; continue 'run;
}
50 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "serializers", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s0a)?.r();
if s0a.is_some() { pc = 95; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 137; continue 'run; }
pc = 92; continue 'run;
}
92 => {
pc = 111; continue 'run;
}
95 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "shouldCopyDefaults", "Z", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 137; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l0a.clone();
s0i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "implicitInitialization", "Z", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 137; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s0i = 1i32;
pc = 138; continue 'run;
}
137 => {
s0i = 0i32;
pc = 138; continue 'run;
}
138 => {
return Ok(Value::I(s0i));
}
139 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "mapFactory", "Lorg/spongepowered/configurate/util/MapFactory;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s1a)?.r();
if s1a.is_some() { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s1i = 0i32;
pc = 41; continue 'run;
}
34 => {
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "header", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 41; continue 'run;
}
41 => {
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "serializers", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s1a)?.r();
if s1a.is_some() { pc = 75; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s1i = 0i32;
pc = 84; continue 'run;
}
75 => {
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "nativeTypes", "Ljava/util/Set;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/Set", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 84; continue 'run;
}
84 => {
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "shouldCopyDefaults", "Z", &s1a)?.i();
if s1i == 0 { pc = 105; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s1i = 1231i32;
pc = 108; continue 'run;
}
105 => {
s1i = 1237i32;
pc = 108; continue 'run;
}
108 => {
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/spongepowered/configurate/AutoValue_ConfigurationOptions", "implicitInitialization", "Z", &s1a)?.i();
if s1i == 0 { pc = 129; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s1i = 1231i32;
pc = 132; continue 'run;
}
129 => {
s1i = 1237i32;
pc = 132; continue 'run;
}
132 => {
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/AutoValue_ConfigurationOptions",
    super_name: "org/spongepowered/configurate/ConfigurationOptions",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/util/MapFactory;Ljava/lang/String;Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;Ljava/util/Set;ZZ)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lorg/spongepowered/configurate/util/MapFactory;Ljava/lang/String;Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;Ljava/util/Set<Ljava/lang/Class<*>;>;ZZ)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mapFactory", descriptor: "()Lorg/spongepowered/configurate/util/MapFactory;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "header", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializers", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nativeTypes", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Set<Ljava/lang/Class<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "shouldCopyDefaults", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "implicitInitialization", descriptor: "()Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "mapFactory", descriptor: "Lorg/spongepowered/configurate/util/MapFactory;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "header", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "serializers", descriptor: "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "nativeTypes", descriptor: "Ljava/util/Set;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Set<Ljava/lang/Class<*>;>;"), annotations: &[] } }, FieldInfo { name: "shouldCopyDefaults", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "implicitInitialization", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
