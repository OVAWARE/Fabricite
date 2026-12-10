#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Character"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 29; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Only single character expected, but received "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
57 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Number", "shortValue", "()S", &[Value::R(s0a.clone())])?.i();
s0i = (s0i as u16) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
76 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = Some(rt.intern("char"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Character", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
s1a = rt.check_cast(s1a.take(), "java/lang/Character")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/CharSerializer", "serialize", "(Ljava/lang/Character;Ljava/util/function/Predicate;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/CharSerializer", "deserialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Character;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/CharSerializer",
    super_name: "org/spongepowered/configurate/serialize/ScalarSerializer",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Character;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/Character;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Character;Ljava/util/function/Predicate<Ljava/lang/Class<*>;>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/Object;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Character;>;"), annotations: &[] },
    record: &[],
};
