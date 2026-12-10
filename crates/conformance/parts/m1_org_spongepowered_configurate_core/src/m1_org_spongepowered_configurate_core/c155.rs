#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "serializers", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "parent", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c155::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c155::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("test"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s1a = Some(rt.intern("serializer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "serializers", "Ljava/util/List;", &s0a)?.r();
s1a = rt.new_object("org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s4a = l2a.clone();
s5a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c157::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = Some(rt.intern("serializer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "type", "()Lio/leangen/geantyref/TypeToken;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s1a = Some(rt.intern("serializer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "serializers", "Ljava/util/List;", &s0a)?.r();
s1a = rt.new_object("org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c155::m15, descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true }, vec![Value::R(s3a.clone())]);
s4a = l2a.clone();
s5a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c157::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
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
s1a = rt.invoke(Call::Virtual, "io/leangen/geantyref/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c155::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = rt.enter(crate::m1_org_spongepowered_configurate_core::c155::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("serializer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "type", "()Lio/leangen/geantyref/TypeToken;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "registerExact", "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s1a = Some(rt.intern("serializer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "serializers", "Ljava/util/List;", &s0a)?.r();
s1a = rt.new_object("org/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c155::m14, descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true }, vec![Value::R(s3a.clone())]);
s4a = l2a.clone();
s5a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c157::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c155::m12, descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true }, vec![]);
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory", "asTypeSerializer", "()Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "register", "(Ljava/util/function/Predicate;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s1a = Some(Obj::class("org/spongepowered/configurate/objectmapping/ConfigSerializable"));
s0i = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/TypeSerializerCollection")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "parent", "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder", "serializers", "Ljava/util/List;", &s3a)?.r();
s4a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m12, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i != s1i { pc = 41; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
41 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/TypeSerializerCollection$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "register", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TT;>;Lorg/spongepowered/configurate/serialize/TypeSerializer<-TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "register", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/serialize/TypeSerializer<-TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "register", descriptor: "(Ljava/util/function/Predicate;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Predicate<Ljava/lang/reflect/Type;>;Lorg/spongepowered/configurate/serialize/TypeSerializer<-TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "register", descriptor: "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lorg/spongepowered/configurate/serialize/ScalarSerializer<TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "register0", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/serialize/TypeSerializer<*>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "registerExact", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TT;>;Lorg/spongepowered/configurate/serialize/TypeSerializer<-TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "registerExact", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;Lorg/spongepowered/configurate/serialize/TypeSerializer<-TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "registerExact", descriptor: "(Lorg/spongepowered/configurate/serialize/ScalarSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lorg/spongepowered/configurate/serialize/ScalarSerializer<TT;>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "registerExact0", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/serialize/TypeSerializer;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/serialize/TypeSerializer<*>;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;"), annotations: &[] }, default: None },
        MethodInfo { name: "registerAll", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "registerAnnotatedObjects", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;)Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAnnotatedTarget", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$registerExact0$1", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$register0$0", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "parent", descriptor: "Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "serializers", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$RegisteredSerializer;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
