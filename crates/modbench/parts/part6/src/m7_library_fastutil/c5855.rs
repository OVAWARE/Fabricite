#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatBidirectionalIterator", "previousFloat", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
l2i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 28; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatBidirectionalIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 28; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatBidirectionalIterator", "previousFloat", "()F", &[Value::R(s0a.clone())])?.f();
pc = 2; continue 'run;
}
28 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.enter(crate::m7_library_fastutil::c5942::m5, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatBidirectionalIterator",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/floats/FloatIterator", "it/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "previousFloat", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "previous", descriptor: "()Ljava/lang/Float;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "back", descriptor: "(I)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(I)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "previous", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator<Ljava/lang/Float;>;"), annotations: &[] },
    record: &[],
};
