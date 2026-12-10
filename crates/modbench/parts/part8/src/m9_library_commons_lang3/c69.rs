#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2i = l1i;
s3a = None;
rt.enter(crate::m9_library_commons_lang3::c70::m28, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
17 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
34 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 56; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 56; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
56 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 66; continue 'run;
}
66 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 99; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l1a.clone();
s1i = l4i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1a = l2a.clone();
s2i = l4i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == s1i { pc = 93; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
93 => {
l4i = l4i.wrapping_add(1i32);
pc = 66; continue 'run;
}
99 => {
s0i = 1i32;
return Ok(Value::I(s0i));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.init("org/apache/commons/lang3/Strings").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c70::m29, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s0i = rt.init("org/apache/commons/lang3/CharSequenceUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c16::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.enter(crate::m9_library_commons_lang3::c69::m0, &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/Strings$CsStrings",
    super_name: "org/apache/commons/lang3/Strings",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/String;Ljava/lang/String;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ZLorg/apache/commons/lang3/Strings$1;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
