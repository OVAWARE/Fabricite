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
s1a = rt.new_object("java/util/concurrent/ConcurrentHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/concurrent/ConcurrentHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "typeMatches", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m1, &[Value::R(s1a.clone())]))?.r();
rt.put_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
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
s0a = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m8, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m2, &[Value::R(s1a.clone())]))?.r();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "typeMatches", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c158::m11, descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/Map", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/serialize/TypeSerializer")?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("org/spongepowered/configurate/serialize/TypeSerializerCollection$NoOp", "INSTANCE", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$NoOp;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = None;
l2a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 49; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s0a)?.r();
if s0a.is_none() { pc = 49; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("TypeSerializerCollection{parent="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", serializers="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", "Ljava/util/List;", &s1a)?.r();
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

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/serialize/TypeSerializerCollection"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/serialize/TypeSerializerCollection")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0i = 1i32;
pc = 56; continue 'run;
}
55 => {
s0i = 0i32;
pc = 56; continue 'run;
}
56 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", "Ljava/util/List;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0i = rt.invoke(Call::Static, "java/util/Objects", "hash", "([Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c155::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/serialize/TypeSerializerCollection", "DEFAULTS", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;")?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection", "serializers", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer", "predicate", "Ljava/util/function/Predicate;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 47; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l3a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer", "serializer", "Lorg/spongepowered/configurate/serialize/TypeSerializer;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
47 => {
pc = 10; continue 'run;
}
50 => {
s0a = rt.get_static("org/spongepowered/configurate/serialize/TypeSerializerCollection$NoOp", "INSTANCE", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$NoOp;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s1a = l1a.clone();
s2a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializerCollection").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m9, &[]))?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "STRING", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "BOOLEAN", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/MapSerializer", "TYPE", "Lio/leangen/geantyref/TypeToken;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/MapSerializer")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c144::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ListSerializer", "TYPE", "Lio/leangen/geantyref/TypeToken;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ListSerializer")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c142::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "BYTE", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "SHORT", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "INTEGER", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "LONG", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "FLOAT", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "DOUBLE", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/objectmapping/ObjectMapper").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c63::m0, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerAnnotatedObjects", "(Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "ENUM", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "CHAR", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "URI", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "URL", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "UUID", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "PATTERN", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c130::m1, descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true }, vec![]);
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Objects")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c130::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Ljava/util/function/Predicate;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Booleans", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Booleans")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c123::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Bytes", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Bytes")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c124::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Chars", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Chars")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c125::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Shorts", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Shorts")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c131::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Ints", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Ints")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c128::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Longs", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Longs")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c129::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Floats", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Floats")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c127::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ArraySerializer$Doubles", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ArraySerializer$Doubles")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c126::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c151::m0, descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true }, vec![]);
s2a = rt.new_object("org/spongepowered/configurate/serialize/SetSerializer")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c151::m1, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Ljava/util/function/Predicate;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/ConfigurationNodeSerializer", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.new_object("org/spongepowered/configurate/serialize/ConfigurationNodeSerializer")?;
s3a = s2a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c136::m0, &[Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/PathSerializer", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.get_static("org/spongepowered/configurate/serialize/PathSerializer", "INSTANCE", "Lorg/spongepowered/configurate/serialize/PathSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.get_static("org/spongepowered/configurate/serialize/FileSerializer", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.get_static("org/spongepowered/configurate/serialize/FileSerializer", "INSTANCE", "Lorg/spongepowered/configurate/serialize/FileSerializer;")?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "build", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/serialize/TypeSerializerCollection", "DEFAULTS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/TypeSerializerCollection",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;Ljava/util/List<Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lio/leangen/geantyref/TypeToken;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializer<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializer<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get0", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "childBuilder", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaults", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$get0$0", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;Ljava/util/List;Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$1;)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULTS", descriptor: "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "parent", descriptor: "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "serializers", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer;>;"), annotations: &[] } }, FieldInfo { name: "typeMatches", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/serialize/TypeSerializer<*>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
