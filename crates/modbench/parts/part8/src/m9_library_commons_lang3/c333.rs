#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "toHexString", "(I)Ljava/lang/String;", &[Value::I(s0i)])?.r();
s1a = rt.get_static("java/util/Locale", "ENGLISH", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = match rt.new_object("java/io/StringWriter") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = match rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3i = 2i32;
s2i = s2i.wrapping_mul(s3i);
match rt.invoke(Call::Special, "java/io/StringWriter", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
match rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/CharSequenceTranslator", "translate", "(Ljava/lang/CharSequence;Ljava/io/Writer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/io/StringWriter", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
l2a = s0a.take();
s0a = rt.new_object("java/io/UncheckedIOException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.invoke(Call::Special, "java/io/UncheckedIOException", "<init>", "(Ljava/io/IOException;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 33; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = Some(rt.intern("writer"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
if s0a.is_some() { pc = 12; continue 'run; }
pc = 11; continue 'run;
}
11 => {
return Ok(Value::Void);
}
12 => {
s0i = 0i32;
l3i = s0i;
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 22; continue 'run;
}
22 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 133; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l3i;
s3a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/CharSequenceTranslator", "translate", "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?.i();
l5i = s0i;
s0i = l5i;
if s0i != 0 { pc = 103; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l1a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l6i = s0i;
s0a = l2a.clone();
s1i = l6i;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
l3i = l3i.wrapping_add(1i32);
s0i = l6i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isHighSurrogate", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 22; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0a = l1a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l7i = s0i;
s0i = l7i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLowSurrogate", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 100; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l2a.clone();
s1i = l7i;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
l3i = l3i.wrapping_add(1i32);
pc = 100; continue 'run;
}
100 => {
pc = 22; continue 'run;
}
103 => {
s0i = 0i32;
l6i = s0i;
pc = 106; continue 'run;
}
106 => {
s0i = l6i;
s1i = l5i;
if s0i >= s1i { pc = 130; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0i = l3i;
s1a = l1a.clone();
s2i = l3i;
s1i = rt.invoke(Call::Static, "java/lang/Character", "codePointAt", "(Ljava/lang/CharSequence;I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1i = rt.invoke(Call::Static, "java/lang/Character", "charCount", "(I)I", &[Value::I(s1i)])?.i();
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
l6i = l6i.wrapping_add(1i32);
pc = 106; continue 'run;
}
130 => {
pc = 22; continue 'run;
}
133 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.new_ref_array("org/apache/commons/lang3/text/translate/CharSequenceTranslator", s0i)?;
l2a = s0a.take();
s0a = l2a.clone();
s1i = 0i32;
s2a = l0a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.new_object("org/apache/commons/lang3/text/translate/AggregateTranslator")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = 0i32;
s4a = l2a.clone();
s5i = 1i32;
s6a = l1a.clone();
s6i = rt.array_length(&s6a)?;
s2a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m39, &[Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)]))?.r();
s2a = rt.check_cast(s2a.take(), "[Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;")?;
rt.enter(crate::m9_library_commons_lang3::c332::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 16i32;
s0a = rt.new_array(b'C', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 48i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 49i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 50i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 51i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 52i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 53i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 54i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 55i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 56i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 57i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 65i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 66i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 67i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 68i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 69i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 70i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("org/apache/commons/lang3/text/translate/CharSequenceTranslator", "HEX_DIGITS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "hex", descriptor: "(I)Ljava/lang/String;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;Ljava/io/Writer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "with", descriptor: "([Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;)Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x91, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "HEX_DIGITS", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x421, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
