#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Constraint$Factory", "make", "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c74::m8, descriptor: "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Constraint$Factory", "make", "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c74::m6, descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: true }, vec![]);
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Matches", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Matches", "flags", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;I)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/text/MessageFormat")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Matches", "failureMessage", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = rt.invoke(Call::Static, "java/util/Locale", "getDefault", "()Ljava/util/Locale;", &[])?.r();
rt.invoke(Call::Special, "java/text/MessageFormat", "<init>", "(Ljava/lang/String;Ljava/util/Locale;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s2a = l0a.clone();
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Constraint", "validate", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c74::m7, descriptor: "(Ljava/util/regex/Pattern;Ljava/text/MessageFormat;Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/String;)V", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]);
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 48; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "matches", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = 2i32;
s3a = rt.new_ref_array("java/lang/Object", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = l3a.clone();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6a = l2a.clone();
s6a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/meta/Matches", "value", "()Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s2a = rt.invoke(Call::Virtual, "java/text/MessageFormat", "format", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("org/spongepowered/configurate/objectmapping/meta/Constraint", "validate", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c74::m9, descriptor: "(Ljava/lang/Object;)V", is_static: true }, vec![]);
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
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("A value is required for this field"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/meta/Constraint",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "validate", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "required", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/annotation/Annotation;>()Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<TT;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pattern", descriptor: "()Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "localizedPattern", descriptor: "(Ljava/util/ResourceBundle;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/ResourceBundle;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint$Factory<Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$localizedPattern$5", descriptor: "(Ljava/util/ResourceBundle;Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$localizedPattern$4", descriptor: "(Ljava/util/regex/Pattern;Ljava/text/MessageFormat;Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/String;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$pattern$3", descriptor: "(Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$pattern$2", descriptor: "(Ljava/util/regex/Pattern;Ljava/text/MessageFormat;Lorg/spongepowered/configurate/objectmapping/meta/Matches;Ljava/lang/String;)V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$required$1", descriptor: "(Ljava/lang/annotation/Annotation;Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/meta/Constraint;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$required$0", descriptor: "(Ljava/lang/Object;)V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
