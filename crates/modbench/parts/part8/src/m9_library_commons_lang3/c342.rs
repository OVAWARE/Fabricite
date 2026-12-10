#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c334::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "below", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "above", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "between", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("\\u"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = l1i;
s1a = rt.init("org/apache/commons/lang3/text/translate/CharSequenceTranslator").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c333::m0, &[Value::I(s1i)]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "between", "Z", &s0a)?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "below", "I", &s1a)?.i();
if s0i < s1i { pc = 23; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "above", "I", &s1a)?.i();
if s0i <= s1i { pc = 43; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
25 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "below", "I", &s1a)?.i();
if s0i < s1i { pc = 43; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/UnicodeEscaper", "above", "I", &s1a)?.i();
if s0i > s1i { pc = 43; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
43 => {
s0i = l1i;
s1i = 65535i32;
if s0i <= s1i { pc = 61; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s1a = l0a.clone();
s2i = l1i;
s1a = rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/UnicodeEscaper", "toUtf16Escape", "(I)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 123; continue 'run;
}
61 => {
s0a = l2a.clone();
s1a = Some(rt.intern("\\u"));
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/CharSequenceTranslator", "HEX_DIGITS", "[C")?.r();
s2i = l1i;
s3i = 12i32;
s2i = s2i.wrapping_shr(s3i as u32);
s3i = 15i32;
s2i = s2i & s3i;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/CharSequenceTranslator", "HEX_DIGITS", "[C")?.r();
s2i = l1i;
s3i = 8i32;
s2i = s2i.wrapping_shr(s3i as u32);
s3i = 15i32;
s2i = s2i & s3i;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/CharSequenceTranslator", "HEX_DIGITS", "[C")?.r();
s2i = l1i;
s3i = 4i32;
s2i = s2i.wrapping_shr(s3i as u32);
s3i = 15i32;
s2i = s2i & s3i;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/CharSequenceTranslator", "HEX_DIGITS", "[C")?.r();
s2i = l1i;
s3i = 15i32;
s2i = s2i & s3i;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 123; continue 'run;
}
123 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/UnicodeEscaper",
    super_name: "org/apache/commons/lang3/text/translate/CodePointTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "above", descriptor: "(I)Lorg/apache/commons/lang3/text/translate/UnicodeEscaper;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "below", descriptor: "(I)Lorg/apache/commons/lang3/text/translate/UnicodeEscaper;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "between", descriptor: "(II)Lorg/apache/commons/lang3/text/translate/UnicodeEscaper;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "outsideOf", descriptor: "(II)Lorg/apache/commons/lang3/text/translate/UnicodeEscaper;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(IIZ)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toUtf16Escape", descriptor: "(I)Ljava/lang/String;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(ILjava/io/Writer;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "below", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "above", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "between", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
