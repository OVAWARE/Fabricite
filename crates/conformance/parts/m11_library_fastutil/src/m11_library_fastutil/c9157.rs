#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c9147::m0, &[Value::R(s0a.clone())])?;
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/Set"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Set")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObjectSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
36 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObjectSet", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObjectSet", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObjectSet", "iterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 47; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0i = l1i;
s1a = l4a.clone();
if s1a.is_some() { pc = 37; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s1i = 0i32;
pc = 42; continue 'run;
}
37 => {
s1a = l4a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 42; continue 'run;
}
42 => {
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
pc = 12; continue 'run;
}
47 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/AbstractObjectSet",
    super_name: "it/unimi/dsi/fastutil/objects/AbstractObjectCollection",
    interfaces: &["java/lang/Cloneable", "it/unimi/dsi/fastutil/objects/ObjectSet"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<K:Ljava/lang/Object;>Lit/unimi/dsi/fastutil/objects/AbstractObjectCollection<TK;>;Ljava/lang/Cloneable;Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] },
    record: &[],
};
