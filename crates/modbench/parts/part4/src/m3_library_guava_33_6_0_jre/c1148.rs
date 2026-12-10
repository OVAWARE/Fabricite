#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/escape/ArrayBasedEscaperMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1149::m0, &[Value::R(s1a.clone())]))?.r();
s2i = l2i;
s3i = l3i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1151::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/escape/ArrayBasedEscaperMap", "getReplacementArray", "()[[C", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/escape/ArrayBasedCharEscaper", "replacements", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "replacements", "[[C", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.put_field("com/google/common/escape/ArrayBasedCharEscaper", "replacementsLength", &s0a, Value::I(s1i))?;
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 36; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 0i32;
l3i = s0i;
s0i = 65535i32;
l2i = s0i;
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMin", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMax", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0i = 0i32;
l2i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 67; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "replacementsLength", "I", &s1a)?.i();
if s0i >= s1i { pc = 38; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "replacements", "[[C", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 54; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMax", "C", &s1a)?.i();
if s0i > s1i { pc = 54; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMin", "C", &s1a)?.i();
if s0i >= s1i { pc = 61; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/ArrayBasedCharEscaper", "escapeSlow", "(Ljava/lang/String;I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
61 => {
l2i = l2i.wrapping_add(1i32);
pc = 7; continue 'run;
}
67 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "replacementsLength", "I", &s1a)?.i();
if s0i >= s1i { pc = 21; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "replacements", "[[C", &s0a)?.r();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMin", "C", &s1a)?.i();
if s0i < s1i { pc = 39; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/escape/ArrayBasedCharEscaper", "safeMax", "C", &s1a)?.i();
if s0i > s1i { pc = 39; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/google/common/escape/ArrayBasedCharEscaper", "escapeUnsafe", "(C)[C", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/escape/ArrayBasedCharEscaper",
    super_name: "com/google/common/escape/CharEscaper",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;CC)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/util/Map<Ljava/lang/Character;Ljava/lang/String;>;CC)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/escape/ArrayBasedEscaperMap;CC)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escape", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escape", descriptor: "(C)[C", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escapeUnsafe", descriptor: "(C)[C", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "replacements", descriptor: "[[C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "replacementsLength", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "safeMin", descriptor: "C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "safeMax", descriptor: "C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
