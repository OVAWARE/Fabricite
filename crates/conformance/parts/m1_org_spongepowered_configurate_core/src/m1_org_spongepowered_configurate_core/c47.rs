#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m1_org_spongepowered_configurate_core::c50::m1, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null annotation"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "annotation", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_some() { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null type"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
37 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
if s0a.is_some() { pc = 56; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Null factory"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "factory", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "annotation", "Ljava/lang/Class;", &s0a)?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "type", "Ljava/lang/Class;", &s0a)?.r();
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
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "factory", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern("Definition{annotation="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "annotation", "Ljava/lang/Class;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", type="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "type", "Ljava/lang/Class;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", factory="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "factory", "Ljava/lang/Object;", &s1a)?.r();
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

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/objectmapping/Definition"));
if s0i == 0 { pc = 67; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/Definition")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "annotation", "Ljava/lang/Class;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "annotation", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "type", "Ljava/lang/Class;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "type", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "factory", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/Definition", "factory", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0i = 1i32;
pc = 66; continue 'run;
}
65 => {
s0i = 0i32;
pc = 66; continue 'run;
}
66 => {
return Ok(Value::I(s0i));
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "annotation", "Ljava/lang/Class;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "type", "Ljava/lang/Class;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
l1i = s0i;
s0i = l1i;
s1i = 1000003i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/objectmapping/AutoValue_Definition", "factory", "Ljava/lang/Object;", &s1a)?.r();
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
    name: "org/spongepowered/configurate/objectmapping/AutoValue_Definition",
    super_name: "org/spongepowered/configurate/objectmapping/Definition",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Ljava/lang/Object;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<TA;>;Ljava/lang/Class<TT;>;TF;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "annotation", descriptor: "()Ljava/lang/Class;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/lang/Class<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "type", descriptor: "()Ljava/lang/Class;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/lang/Class<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "factory", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()TF;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "annotation", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<TA;>;"), annotations: &[] } }, FieldInfo { name: "type", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<TT;>;"), annotations: &[] } }, FieldInfo { name: "factory", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TF;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<A::Ljava/lang/annotation/Annotation;T:Ljava/lang/Object;F:Ljava/lang/Object;>Lorg/spongepowered/configurate/objectmapping/Definition<TA;TT;TF;>;"), annotations: &[] },
    record: &[],
};
