#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
s2i = l2i;
rt.enter(crate::m7_library_fastutil::c5944::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "l", "Lit/unimi/dsi/fastutil/floats/FloatList;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s1i = l1i;
s2f = l2f;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "add", "(IF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s1i = l1i;
s2f = l2f;
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "set", "(IF)F", &[Value::R(s0a.clone()), Value::I(s1i), Value::F(s2f)])?.f();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s1i = l1i;
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
rt.enter(crate::m7_library_fastutil::c5944::m7, &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s0i = rt.init("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList").and_then(|()| rt.enter(crate::m7_library_fastutil::c4740::m26, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 29; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
29 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5943::m6, &[Value::R(s0a.clone())])?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "this$0", "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", &s0a)?.r();
s0i = rt.init("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList").and_then(|()| rt.enter(crate::m7_library_fastutil::c4740::m26, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
28 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("it/unimi/dsi/fastutil/floats/AbstractFloatList"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList$RandomAccessIter",
    super_name: "it/unimi/dsi/fastutil/floats/FloatIterators$AbstractIndexBasedListIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)F", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IF)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IF)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMaxPos", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(F)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/floats/AbstractFloatList$FloatSubList;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
