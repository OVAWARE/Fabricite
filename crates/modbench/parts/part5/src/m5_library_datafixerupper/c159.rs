#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m5_library_datafixerupper::c165::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/datafixers/util/Either$Right", "value", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s1a)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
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
s0a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Right[\u{1}]", &[], &[(b'L', Value::R(s0a.clone()))])?;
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
if s0a.is_none() { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Either$Right")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Either$Right", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/util/Either$Right",
    super_name: "com/mojang/datafixers/util/Either",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TR;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mapBoth", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<C:Ljava/lang/Object;D:Ljava/lang/Object;>(Ljava/util/function/Function<-TL;+TC;>;Ljava/util/function/Function<-TR;+TD;>;)Lcom/mojang/datafixers/util/Either<TC;TD;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TL;+TT;>;Ljava/util/function/Function<-TR;+TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifLeft", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TL;>;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifRight", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TR;>;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "left", descriptor: "()Ljava/util/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TL;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "right", descriptor: "()Ljava/util/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TR;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<L:Ljava/lang/Object;R:Ljava/lang/Object;>Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] },
    record: &[],
};
