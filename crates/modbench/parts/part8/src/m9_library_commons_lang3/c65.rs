#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("org/apache/commons/lang3/StringUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c65::m84, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0i = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m121, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 39; continue 'run;
}
39 => {
s0i = l6i;
s1i = l2i;
if s0i >= s1i { pc = 128; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1i = l6i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 58; continue 'run;
}
58 => {
s0i = l8i;
s1i = l3i;
if s0i >= s1i { pc = 122; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l1a.clone();
s1i = l8i;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = l7i;
if s0i != s1i { pc = 116; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0i = l7i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isHighSurrogate", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 114; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0i = l8i;
s1i = l5i;
if s0i == s1i { pc = 114; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0i = l6i;
s1i = l4i;
if s0i >= s1i { pc = 116; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l1a.clone();
s1i = l8i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1a = l0a.clone();
s2i = l6i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i != s1i { pc = 116; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
116 => {
l8i = l8i.wrapping_add(1i32);
pc = 58; continue 'run;
}
122 => {
l6i = l6i.wrapping_add(1i32);
pc = 39; continue 'run;
}
128 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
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
s0i = 1i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = l4i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 34; continue 'run;
}
34 => {
s0i = l6i;
s1i = l2i;
if s0i >= s1i { pc = 123; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s1i = l6i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 53; continue 'run;
}
53 => {
s0i = l8i;
s1i = l4i;
if s0i >= s1i { pc = 117; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s1i = l8i;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = l7i;
if s0i != s1i { pc = 111; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0i = l7i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isHighSurrogate", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 109; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = l8i;
s1i = l5i;
if s0i == s1i { pc = 109; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0i = l6i;
s1i = l3i;
if s0i >= s1i { pc = 111; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s1i = l8i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1a = l0a.clone();
s2i = l6i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i != s1i { pc = 111; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
111 => {
l8i = l8i.wrapping_add(1i32);
pc = 53; continue 'run;
}
117 => {
l6i = l6i.wrapping_add(1i32);
pc = 34; continue 'run;
}
123 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m84(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = 1i32;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m244(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
rt.put_static("org/apache/commons/lang3/StringUtils", "NULL", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("\\p{InCombiningDiacriticalMarks}+"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("org/apache/commons/lang3/StringUtils", "STRIP_ACCENTS_PATTERN", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/StringUtils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "abbreviate", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abbreviate", descriptor: "(Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abbreviate", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abbreviate", descriptor: "(Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "abbreviateMiddle", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendIfMissing", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "appendIfMissingIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "capitalize", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "center", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "center", descriptor: "(Ljava/lang/String;IC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "center", descriptor: "(Ljava/lang/String;ILjava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "chomp", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "chomp", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "chop", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/String;Ljava/lang/String;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/String;Ljava/lang/String;Z)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "compareIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;Z)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/CharSequence;I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "(Ljava/lang/CharSequence;[C)Z", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "containsAnyIgnoreCase", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "containsIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "containsNone", descriptor: "(Ljava/lang/CharSequence;[C)Z", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsNone", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsOnly", descriptor: "(Ljava/lang/CharSequence;[C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsOnly", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsWhitespace", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "convertRemainingAccentCharacters", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "countMatches", descriptor: "(Ljava/lang/CharSequence;C)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "countMatches", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultIfBlank", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/CharSequence;>(TT;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultIfEmpty", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/CharSequence;>(TT;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultString", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultString", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "deleteWhitespace", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endsWith", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "endsWithAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "endsWithIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equalsAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equalsAnyIgnoreCase", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equalsIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "firstNonBlank", descriptor: "([Ljava/lang/CharSequence;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T::Ljava/lang/CharSequence;>([TT;)TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "firstNonEmpty", descriptor: "([Ljava/lang/CharSequence;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T::Ljava/lang/CharSequence;>([TT;)TT;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "getBytes", descriptor: "(Ljava/lang/String;Ljava/nio/charset/Charset;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBytes", descriptor: "(Ljava/lang/String;Ljava/lang/String;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCommonPrefix", descriptor: "([Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDigits", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFuzzyDistance", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Ljava/util/Locale;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getIfBlank", descriptor: "(Ljava/lang/CharSequence;Ljava/util/function/Supplier;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/CharSequence;>(TT;Ljava/util/function/Supplier<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getIfEmpty", descriptor: "(Ljava/lang/CharSequence;Ljava/util/function/Supplier;)Ljava/lang/CharSequence;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T::Ljava/lang/CharSequence;>(TT;Ljava/util/function/Supplier<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getJaroWinklerDistance", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)D", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getLevenshteinDistance", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getLevenshteinDistance", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAny", descriptor: "(Ljava/lang/CharSequence;[C)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAny", descriptor: "(Ljava/lang/CharSequence;I[C)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAny", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/String;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAnyBut", descriptor: "(Ljava/lang/CharSequence;[C)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfAnyBut", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfDifference", descriptor: "([Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfDifference", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "indexOfIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isAllBlank", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllEmpty", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllLowerCase", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllUpperCase", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAlpha", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAlphanumeric", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAlphanumericSpace", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAlphaSpace", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAnyBlank", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAnyEmpty", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAsciiPrintable", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isBlank", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: Some(m84 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isMixedCase", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNoneBlank", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNoneEmpty", descriptor: "([Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotBlank", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNotEmpty", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNumeric", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNumericSpace", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWhitespace", descriptor: "(Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([ZC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([ZCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([BC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([BCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([CC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([CCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([DC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([DCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([FC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([FCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([IC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([ICII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/Iterable;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;C)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/Iterable;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/lang/String;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/Iterator;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Iterator<*>;C)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/Iterator;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Iterator<*>;Ljava/lang/String;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/List;CII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/List<*>;CII)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/List;Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/List<*>;Ljava/lang/String;II)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([JC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([JCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;CII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([SC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([SCII)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;)Ljava/lang/String;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "joinWith", descriptor: "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOfAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOfIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lastIndexOfIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lastOrdinalIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "left", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leftPad", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leftPad", descriptor: "(Ljava/lang/String;IC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leftPad", descriptor: "(Ljava/lang/String;ILjava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "(Ljava/lang/CharSequence;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lowerCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lowerCase", descriptor: "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "matches", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mid", descriptor: "(Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "normalizeSpace", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ordinalIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ordinalIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;IZ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "overlay", descriptor: "(Ljava/lang/String;Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prependIfMissing", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "prependIfMissingIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeEnd", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeEndIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeFirst", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removePattern", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeStart", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeStart", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeStartIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "repeat", descriptor: "(CI)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "repeat", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "repeat", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceAll", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceChars", descriptor: "(Ljava/lang/String;CC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChars", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceEach", descriptor: "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceEach", descriptor: "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;ZI)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceEachRepeatedly", descriptor: "(Ljava/lang/String;[Ljava/lang/String;[Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceFirst", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceOnce", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceOnceIgnoreCase", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replacePattern", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "reverse", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverseDelimited", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "right", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rightPad", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rightPad", descriptor: "(Ljava/lang/String;IC)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rightPad", descriptor: "(Ljava/lang/String;ILjava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rotate", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "split", descriptor: "(Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "split", descriptor: "(Ljava/lang/String;C)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "split", descriptor: "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "split", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByCharacterType", descriptor: "(Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByCharacterType", descriptor: "(Ljava/lang/String;Z)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByCharacterTypeCamelCase", descriptor: "(Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByWholeSeparator", descriptor: "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByWholeSeparator", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByWholeSeparatorPreserveAllTokens", descriptor: "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByWholeSeparatorPreserveAllTokens", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitByWholeSeparatorWorker", descriptor: "(Ljava/lang/String;Ljava/lang/String;IZ)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitPreserveAllTokens", descriptor: "(Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitPreserveAllTokens", descriptor: "(Ljava/lang/String;C)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitPreserveAllTokens", descriptor: "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitPreserveAllTokens", descriptor: "(Ljava/lang/String;Ljava/lang/String;I)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitWorker", descriptor: "(Ljava/lang/String;CZ)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "splitWorker", descriptor: "(Ljava/lang/String;Ljava/lang/String;IZ)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startsWith", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "startsWithAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "startsWithIgnoreCase", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "strip", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "strip", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripAccents", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripAll", descriptor: "([Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripAll", descriptor: "([Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripEnd", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripStart", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripToEmpty", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stripToNull", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substring", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substring", descriptor: "(Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringAfter", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringAfter", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringAfterLast", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringAfterLast", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringBefore", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringBefore", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringBeforeLast", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringBetween", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringBetween", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "substringsBetween", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swapCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toCodePoints", descriptor: "(Ljava/lang/CharSequence;)[I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toEncodedString", descriptor: "([BLjava/nio/charset/Charset;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toRootLowerCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toRootUpperCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "([BLjava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "trim", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trimToEmpty", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trimToNull", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "truncate", descriptor: "(Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "truncate", descriptor: "(Ljava/lang/String;II)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uncapitalize", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "upperCase", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "upperCase", descriptor: "(Ljava/lang/String;Ljava/util/Locale;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "([C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapIfMissing", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapIfMissing", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$stripAll$0", descriptor: "([Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m244 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ELLIPSIS3", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("...")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SPACE", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str(" ")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NULL", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "LF", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("\n")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CR", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("\r")), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INDEX_NOT_FOUND", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "PAD_LIMIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(8192)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_TTL", descriptor: "I", is_static: true, constant: Some(Constant::Int(5)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "STRIP_ACCENTS_PATTERN", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
