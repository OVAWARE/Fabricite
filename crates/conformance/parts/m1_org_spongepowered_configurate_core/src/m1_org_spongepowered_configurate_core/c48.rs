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
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c52::m1, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null name"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "name", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_some() { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null resolvedType"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
37 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "resolvedType", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
if s0a.is_some() { pc = 56; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null constraints"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "constraints", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
if s0a.is_some() { pc = 76; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null processors"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
76 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "processors", &s0a, Value::R(s1a.clone()))?;
s0a = l5a.clone();
if s0a.is_some() { pc = 97; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null deserializer"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
97 => {
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "deserializer", &s0a, Value::R(s1a.clone()))?;
s0a = l6a.clone();
if s0a.is_some() { pc = 118; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null serializer"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
118 => {
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "serializer", &s0a, Value::R(s1a.clone()))?;
s0a = l7a.clone();
if s0a.is_some() { pc = 139; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null nodeResolver"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
139 => {
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "nodeResolver", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "name", "Ljava/lang/String;", &s0a)?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "resolvedType", "Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "constraints", "Ljava/util/List;", &s0a)?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "processors", "Ljava/util/List;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "deserializer", "Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "serializer", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "nodeResolver", "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &s0a)?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("FieldData{name="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "name", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", resolvedType="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "resolvedType", "Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", constraints="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "constraints", "Ljava/util/List;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", processors="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "processors", "Ljava/util/List;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", deserializer="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "deserializer", "Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", serializer="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "serializer", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", nodeResolver="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "nodeResolver", "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/objectmapping/FieldData"));
if s0i == 0 { pc = 127; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/FieldData")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "name", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "name", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "resolvedType", "Ljava/lang/reflect/AnnotatedType;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "resolvedType", "()Ljava/lang/reflect/AnnotatedType;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "constraints", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "constraints", "()Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "processors", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "processors", "()Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "deserializer", "Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "deserializer", "()Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "serializer", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "serializer", "()Lorg/spongepowered/configurate/util/CheckedFunction;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "nodeResolver", "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/FieldData", "nodeResolver", "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 125; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0i = 1i32;
pc = 126; continue 'run;
}
125 => {
s0i = 0i32;
pc = 126; continue 'run;
}
126 => {
return Ok(Value::I(s0i));
}
127 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "name", "Ljava/lang/String;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "resolvedType", "Ljava/lang/reflect/AnnotatedType;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "constraints", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "processors", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "deserializer", "Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "serializer", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_FieldData", "nodeResolver", "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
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
    name: "org/spongepowered/configurate/objectmapping/AutoValue_FieldData",
    super_name: "org/spongepowered/configurate/objectmapping/FieldData",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/util/List;Ljava/util/List;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;Lorg/spongepowered/configurate/util/CheckedFunction;Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/String;Ljava/lang/reflect/AnnotatedType;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Constraint<*>;>;Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Processor<*>;>;Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer<TI;>;Lorg/spongepowered/configurate/util/CheckedFunction<TO;Ljava/lang/Object;Ljava/lang/Exception;>;Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolvedType", descriptor: "()Ljava/lang/reflect/AnnotatedType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "constraints", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Constraint<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "processors", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Processor<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "deserializer", descriptor: "()Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer<TI;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "serializer", descriptor: "()Lorg/spongepowered/configurate/util/CheckedFunction;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lorg/spongepowered/configurate/util/CheckedFunction<TO;Ljava/lang/Object;Ljava/lang/Exception;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nodeResolver", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "resolvedType", descriptor: "Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "constraints", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Constraint<*>;>;"), annotations: &[] } }, FieldInfo { name: "processors", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/objectmapping/meta/Processor<*>;>;"), annotations: &[] } }, FieldInfo { name: "deserializer", descriptor: "Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lorg/spongepowered/configurate/objectmapping/FieldData$Deserializer<TI;>;"), annotations: &[] } }, FieldInfo { name: "serializer", descriptor: "Lorg/spongepowered/configurate/util/CheckedFunction;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lorg/spongepowered/configurate/util/CheckedFunction<TO;Ljava/lang/Object;Ljava/lang/Exception;>;"), annotations: &[] } }, FieldInfo { name: "nodeResolver", descriptor: "Lorg/spongepowered/configurate/objectmapping/meta/NodeResolver;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>Lorg/spongepowered/configurate/objectmapping/FieldData<TI;TO;>;"), annotations: &[] },
    record: &[],
};
