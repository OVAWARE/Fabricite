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
rt.enter(crate::m3_library_guava_33_6_0_jre::c1154::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = rt.init("com/google/common/escape/Platform").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1161::m1, &[]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 21; continue 'run;
}
21 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 152; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/CharEscaper", "escape", "(C)[C", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l8a = s0a.take();
s0a = l8a.clone();
if s0a.is_some() { pc = 45; continue 'run; }
pc = 42; continue 'run;
}
42 => {
pc = 146; continue 'run;
}
45 => {
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = l2i;
s1i = l7i;
s0i = s0i.wrapping_sub(s1i);
l10i = s0i;
s0i = l6i;
s1i = l10i;
s0i = s0i.wrapping_add(s1i);
s1i = l9i;
s0i = s0i.wrapping_add(s1i);
l11i = s0i;
s0i = l5i;
s1i = l11i;
if s0i >= s1i { pc = 94; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0i = l11i;
s1i = 2i32;
s2i = l3i;
s3i = l2i;
s2i = s2i.wrapping_sub(s3i);
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
l5i = s0i;
s0a = l4a.clone();
s1i = l6i;
s2i = l5i;
s0a = rt.init("com/google/common/escape/CharEscaper").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1151::m4, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
l4a = s0a.take();
pc = 94; continue 'run;
}
94 => {
s0i = l10i;
if s0i <= 0 { pc = 117; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l1a.clone();
s1i = l7i;
s2i = l2i;
s3a = l4a.clone();
s4i = l6i;
rt.invoke(Call::Virtual, "java/lang/String", "getChars", "(II[CI)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?;
s0i = l6i;
s1i = l10i;
s0i = s0i.wrapping_add(s1i);
l6i = s0i;
pc = 117; continue 'run;
}
117 => {
s0i = l9i;
if s0i <= 0 { pc = 141; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l8a.clone();
s1i = 0i32;
s2a = l4a.clone();
s3i = l6i;
s4i = l9i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0i = l6i;
s1i = l9i;
s0i = s0i.wrapping_add(s1i);
l6i = s0i;
pc = 141; continue 'run;
}
141 => {
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l7i = s0i;
pc = 146; continue 'run;
}
146 => {
l2i = l2i.wrapping_add(1i32);
pc = 21; continue 'run;
}
152 => {
s0i = l3i;
s1i = l7i;
s0i = s0i.wrapping_sub(s1i);
l8i = s0i;
s0i = l8i;
if s0i <= 0 { pc = 203; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0i = l6i;
s1i = l8i;
s0i = s0i.wrapping_add(s1i);
l9i = s0i;
s0i = l5i;
s1i = l9i;
if s0i >= s1i { pc = 188; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l4a.clone();
s1i = l6i;
s2i = l9i;
s0a = rt.init("com/google/common/escape/CharEscaper").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1151::m4, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
l4a = s0a.take();
pc = 188; continue 'run;
}
188 => {
s0a = l1a.clone();
s1i = l7i;
s2i = l3i;
s3a = l4a.clone();
s4i = l6i;
rt.invoke(Call::Virtual, "java/lang/String", "getChars", "(II[CI)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?;
s0i = l9i;
l6i = s0i;
pc = 203; continue 'run;
}
203 => {
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3i = 0i32;
s4i = l6i;
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i >= 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Cannot increase internal buffer any further"));
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0i = l2i;
s0a = rt.new_array(b'C', s0i)?;
l3a = s0a.take();
s0i = l1i;
if s0i <= 0 { pc = 30; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l3a.clone();
s3i = 0i32;
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/escape/CharEscaper",
    super_name: "com/google/common/escape/Escaper",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escape", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escape", descriptor: "(C)[C", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escapeSlow", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "growBuffer", descriptor: "([CII)[C", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEST_PAD_MULTIPLIER", descriptor: "I", is_static: true, constant: Some(Constant::Int(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
