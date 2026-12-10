#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
32 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/StringBuilder"));
if s0i == 0 { pc = 54; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/StringBuilder")?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
54 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/StringBuffer"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/StringBuffer")?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
76 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
s3a = rt.check_cast(s3a.take(), "java/lang/String")?;
s4i = l4i;
s5i = l5i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "regionMatches", "(ZILjava/lang/String;II)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.i();
return Ok(Value::I(s0i));
}
32 => {
s0i = l2i;
l6i = s0i;
s0i = l4i;
l7i = s0i;
s0i = l5i;
l8i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l9i = s0i;
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l4i;
s0i = s0i.wrapping_sub(s1i);
l10i = s0i;
s0i = l2i;
if s0i < 0 { pc = 78; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = l4i;
if s0i < 0 { pc = 78; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0i = l5i;
if s0i >= 0 { pc = 80; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
80 => {
s0i = l9i;
s1i = l5i;
if s0i < s1i { pc = 94; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0i = l10i;
s1i = l5i;
if s0i >= s1i { pc = 96; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
96 => {
s0i = l8i;
l8i = l8i.wrapping_add(-1i32);
if s0i <= 0 { pc = 185; continue 'run; }
pc = 104; continue 'run;
}
104 => {
s0a = l0a.clone();
s1i = l6i;
l6i = l6i.wrapping_add(1i32);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l11i = s0i;
s0a = l3a.clone();
s1i = l7i;
l7i = l7i.wrapping_add(1i32);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l12i = s0i;
s0i = l11i;
s1i = l12i;
if s0i != s1i { pc = 140; continue 'run; }
pc = 137; continue 'run;
}
137 => {
pc = 96; continue 'run;
}
140 => {
s0i = l1i;
if s0i != 0 { pc = 146; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
146 => {
s0i = l11i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(C)C", &[Value::I(s0i)])?.i();
l13i = s0i;
s0i = l12i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(C)C", &[Value::I(s0i)])?.i();
l14i = s0i;
s0i = l13i;
s1i = l14i;
if s0i == s1i { pc = 182; continue 'run; }
pc = 167; continue 'run;
}
167 => {
s0i = l13i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "toLowerCase", "(C)C", &[Value::I(s0i)])?.i();
s1i = l14i;
s1i = rt.invoke(Call::Static, "java/lang/Character", "toLowerCase", "(C)C", &[Value::I(s1i)])?.i();
if s0i == s1i { pc = 182; continue 'run; }
pc = 180; continue 'run;
}
180 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
182 => {
pc = 96; continue 'run;
}
185 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/CharSequenceUtils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "checkLaterThan1", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "regionMatches", descriptor: "(Ljava/lang/CharSequence;ZILjava/lang/CharSequence;II)Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subSequence", descriptor: "(Ljava/lang/CharSequence;I)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCharArray", descriptor: "(Ljava/lang/CharSequence;)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
    ],
    fields: &[FieldInfo { name: "NOT_FOUND", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TO_STRING_LIMIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
