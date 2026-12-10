#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 32i32;
s1a = rt.new_array(b'I', s1i)?;
rt.put_field("com/google/gson/stream/JsonWriter", "stack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonWriter", "stackSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 6i32;
rt.enter(crate::m1_library_gson::c218::m18, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
rt.put_field("com/google/gson/stream/JsonWriter", "strictness", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/stream/JsonWriter", "serializeNulls", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("out == null"));
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/io/Writer")?;
rt.put_field("com/google/gson/stream/JsonWriter", "out", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/FormattingStyle", "COMPACT", "Lcom/google/gson/FormattingStyle;")?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setFormattingStyle", "(Lcom/google/gson/FormattingStyle;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/FormattingStyle", "COMPACT", "Lcom/google/gson/FormattingStyle;")?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setFormattingStyle", "(Lcom/google/gson/FormattingStyle;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 28; continue 'run;
}
17 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/FormattingStyle", "PRETTY", "Lcom/google/gson/FormattingStyle;")?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "withIndent", "(Ljava/lang/String;)Lcom/google/gson/FormattingStyle;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setFormattingStyle", "(Lcom/google/gson/FormattingStyle;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 28; continue 'run;
}
28 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/FormattingStyle")?;
rt.put_field("com/google/gson/stream/JsonWriter", "formattingStyle", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = Some(rt.intern(","));
rt.put_field("com/google/gson/stream/JsonWriter", "formattedComma", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "usesSpaceAfterSeparators", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = Some(rt.intern(": "));
rt.put_field("com/google/gson/stream/JsonWriter", "formattedColon", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "getNewline", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1a = Some(rt.intern(", "));
rt.put_field("com/google/gson/stream/JsonWriter", "formattedComma", &s0a, Value::R(s1a.clone()))?;
pc = 61; continue 'run;
}
55 => {
s0a = l0a.clone();
s1a = Some(rt.intern(":"));
rt.put_field("com/google/gson/stream/JsonWriter", "formattedColon", &s0a, Value::R(s1a.clone()))?;
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "getNewline", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s1a.clone())])?.i();
if s1i == 0 { pc = 92; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "getIndent", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s1a.clone())])?.i();
if s1i == 0 { pc = 92; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s1i = 1i32;
pc = 93; continue 'run;
}
92 => {
s1i = 0i32;
pc = 93; continue 'run;
}
93 => {
rt.put_field("com/google/gson/stream/JsonWriter", "usesEmptyNewlineAndIndent", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1i = l1i;
if s1i == 0 { pc = 11; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
pc = 14; continue 'run;
}
11 => {
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
pc = 14; continue 'run;
}
14 => {
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/Strictness")?;
rt.put_field("com/google/gson/stream/JsonWriter", "strictness", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/gson/stream/JsonWriter", "htmlSafe", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "htmlSafe", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/gson/stream/JsonWriter", "serializeNulls", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "serializeNulls", "Z", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 1i32;
s2i = 91i32;
s0a = rt.enter(crate::m1_library_gson::c218::m16, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s2i = 2i32;
s3i = 93i32;
s0a = rt.enter(crate::m1_library_gson::c218::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 3i32;
s2i = 123i32;
s0a = rt.enter(crate::m1_library_gson::c218::m16, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 3i32;
s2i = 5i32;
s3i = 125i32;
s0a = rt.enter(crate::m1_library_gson::c218::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.enter(crate::m1_library_gson::c218::m18, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1i = l2i;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m1_library_gson::c218::m19, &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s1i = l2i;
if s0i == s1i { pc = 28; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l4i;
s1i = l1i;
if s0i == s1i { pc = 28; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Nesting problem."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
28 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 65; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Dangling name: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
65 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonWriter", "stackSize", &s0a, Value::I(s1i))?;
s0i = l4i;
s1i = l2i;
if s0i != s1i { pc = 85; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m36, &[Value::R(s0a.clone())])?;
pc = 85; continue 'run;
}
85 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1i = l3i;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 29; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s2a)?.i();
s3i = 2i32;
s2i = s2i.wrapping_mul(s3i);
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonWriter", "stack", &s0a, Value::R(s1a.clone()))?;
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/stream/JsonWriter", "stackSize", &s2a, Value::I(s3i))?;
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s0a)?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("JsonWriter is closed."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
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
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(rt.intern("name == null"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Already wrote a name, expecting a value."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
24 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m1_library_gson::c218::m19, &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 3i32;
if s0i == s1i { pc = 49; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l2i;
s1i = 5i32;
if s0i == s1i { pc = 49; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Please begin an object before writing a name."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
49 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/stream/JsonWriter", "deferredName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 24; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m37, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s1a)?.r();
rt.enter(crate::m1_library_gson::c218::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonWriter", "deferredName", &s0a, Value::R(s1a.clone()))?;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m1_library_gson::c218::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1i = l1i;
if s1i == 0 { pc = 21; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s1a = Some(rt.intern("true"));
pc = 23; continue 'run;
}
21 => {
s1a = Some(rt.intern("false"));
pc = 23; continue 'run;
}
23 => {
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s1a.clone())])?.i();
if s1i == 0 { pc = 33; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s1a = Some(rt.intern("true"));
pc = 35; continue 'run;
}
33 => {
s1a = Some(rt.intern("false"));
pc = 35; continue 'run;
}
35 => {
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isNaN", "(F)Z", &[Value::F(s0f)])?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "isInfinite", "(F)Z", &[Value::F(s0f)])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Numeric values must be finite, but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3f = l1f;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(F)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::F(s3f)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
55 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1f = l1f;
s1a = rt.invoke(Call::Static, "java/lang/Float", "toString", "(F)Ljava/lang/String;", &[Value::F(s1f)])?.r();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0d = l1d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0d = l1d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Numeric values must be finite, but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3d = l1d;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
55 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1d = l1d;
s1a = rt.invoke(Call::Static, "java/lang/Double", "toString", "(D)Ljava/lang/String;", &[Value::D(s1d)])?.r();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1j = l1j;
s1a = rt.invoke(Call::Static, "java/lang/Long", "toString", "(J)Ljava/lang/String;", &[Value::J(s1j)])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.init("com/google/gson/stream/JsonWriter").and_then(|()| rt.enter(crate::m1_library_gson::c218::m34, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 158; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l2a.clone();
s1a = Some(rt.intern("-Infinity"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 58; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l2a.clone();
s1a = Some(rt.intern("Infinity"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 58; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l2a.clone();
s1a = Some(rt.intern("NaN"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 95; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 158; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Numeric values must be finite, but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
95 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/lang/Float"));
if Rt::strings_equal(&s0a, &s1a) { pc = 158; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/lang/Double"));
if Rt::strings_equal(&s0a, &s1a) { pc = 158; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "VALID_JSON_NUMBER_PATTERN", "Ljava/util/regex/Pattern;")?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "matches", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 158; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("String created by "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not a valid JSON number: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
158 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "deferredName", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 28; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "serializeNulls", "Z", &s0a)?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
pc = 28; continue 'run;
}
21 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonWriter", "deferredName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
28 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = Some(rt.intern("null"));
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m22, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m38, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s0a)?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("JsonWriter is closed."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "flush", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
s1i = 1i32;
if s0i > s1i { pc = 35; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = l1i;
s1i = 1i32;
if s0i != s1i { pc = 46; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "stack", "[I", &s0a)?.r();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 7i32;
if s0i == s1i { pc = 46; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Incomplete document"));
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
46 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonWriter", "stackSize", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Integer"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Long"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Byte"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Short"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/math/BigDecimal"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/math/BigInteger"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/concurrent/atomic/AtomicInteger"));
if Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/concurrent/atomic/AtomicLong"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 59; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0i = 1i32;
pc = 60; continue 'run;
}
59 => {
s0i = 0i32;
pc = 60; continue 'run;
}
60 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "htmlSafe", "Z", &s0a)?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
pc = 16; continue 'run;
}
13 => {
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
pc = 16; continue 'run;
}
16 => {
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1i = 34i32;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = 0i32;
l3i = s0i;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 142; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l1a.clone();
s1i = l5i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l6i = s0i;
s0i = l6i;
s1i = 128i32;
if s0i >= s1i { pc = 74; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l2a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 103; continue 'run; }
pc = 71; continue 'run;
}
71 => {
pc = 136; continue 'run;
}
74 => {
s0i = l6i;
s1i = 8232i32;
if s0i != s1i { pc = 90; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = Some(rt.intern("\\u2028"));
l7a = s0a.take();
pc = 103; continue 'run;
}
90 => {
s0i = l6i;
s1i = 8233i32;
if s0i != s1i { pc = 136; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = Some(rt.intern("\\u2029"));
l7a = s0a.take();
pc = 103; continue 'run;
}
103 => {
s0i = l3i;
s1i = l5i;
if s0i >= s1i { pc = 122; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l1a.clone();
s2i = l3i;
s3i = l5i;
s4i = l3i;
s3i = s3i.wrapping_sub(s4i);
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;II)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
pc = 122; continue 'run;
}
122 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l7a.clone();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = l5i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
pc = 136; continue 'run;
}
136 => {
l5i = l5i.wrapping_add(1i32);
pc = 37; continue 'run;
}
142 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 161; continue 'run; }
pc = 148; continue 'run;
}
148 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l1a.clone();
s2i = l3i;
s3i = l4i;
s4i = l3i;
s3i = s3i.wrapping_sub(s4i);
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;II)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1i = 34i32;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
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
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "usesEmptyNewlineAndIndent", "Z", &s0a)?.i();
if s0i == 0 { pc = 8; continue 'run; }
pc = 7; continue 'run;
}
7 => {
return Ok(Value::Void);
}
8 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "getNewline", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
l1i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonWriter", "stackSize", "I", &s0a)?.i();
l2i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l1i;
s1i = l2i;
if s0i >= s1i { pc = 54; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/FormattingStyle", "getIndent", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l1i = l1i.wrapping_add(1i32);
pc = 29; continue 'run;
}
54 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m1_library_gson::c218::m19, &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s1i = 5i32;
if s0i != s1i { pc = 24; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattedComma", "Ljava/lang/String;", &s1a)?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 39; continue 'run;
}
24 => {
s0i = l1i;
s1i = 3i32;
if s0i == s1i { pc = 39; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Nesting problem."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
39 => {
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m36, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 4i32;
rt.enter(crate::m1_library_gson::c218::m20, &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m1_library_gson::c218::m19, &[Value::R(s0a.clone())])?.i();
pc = match s0i { 1i32 => 78, 2i32 => 90, 3i32 => 129, 4i32 => 109, 5i32 => 129, 6i32 => 69, 7i32 => 48, _ => 129 }; continue 'run;
}
48 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 69; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("JSON must have only one top-level value."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
69 => {
s0a = l0a.clone();
s1i = 7i32;
rt.enter(crate::m1_library_gson::c218::m20, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 139; continue 'run;
}
78 => {
s0a = l0a.clone();
s1i = 2i32;
rt.enter(crate::m1_library_gson::c218::m20, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m36, &[Value::R(s0a.clone())])?;
pc = 139; continue 'run;
}
90 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattedComma", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c218::m36, &[Value::R(s0a.clone())])?;
pc = 139; continue 'run;
}
109 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonWriter", "out", "Ljava/io/Writer;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonWriter", "formattedColon", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1i = 5i32;
rt.enter(crate::m1_library_gson::c218::m20, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 139; continue 'run;
}
129 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Nesting problem."));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
139 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][-+]?[0-9]+)?"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/stream/JsonWriter", "VALID_JSON_NUMBER_PATTERN", Value::R(s0a.clone()))?;
s0i = 128i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
rt.put_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", Value::R(s0a.clone()))?;
s0i = 0i32;
l0i = s0i;
pc = 20; continue 'run;
}
20 => {
s0i = l0i;
s1i = 31i32;
if s0i > s1i { pc = 54; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = l0i;
s2a = Some(rt.intern("\\u%04x"));
s3i = 1i32;
s3a = rt.new_ref_array("java/lang/Object", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6i = l0i;
s6a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s6i)])?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s2a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l0i = l0i.wrapping_add(1i32);
pc = 20; continue 'run;
}
54 => {
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 34i32;
s2a = Some(rt.intern("\\\""));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 92i32;
s2a = Some(rt.intern("\\\\"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 9i32;
s2a = Some(rt.intern("\\t"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 8i32;
s2a = Some(rt.intern("\\b"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 10i32;
s2a = Some(rt.intern("\\n"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 13i32;
s2a = Some(rt.intern("\\r"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 12i32;
s2a = Some(rt.intern("\\f"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/String;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/String;")?;
rt.put_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 60i32;
s2a = Some(rt.intern("\\u003c"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 62i32;
s2a = Some(rt.intern("\\u003e"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 38i32;
s2a = Some(rt.intern("\\u0026"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 61i32;
s2a = Some(rt.intern("\\u003d"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = rt.get_static("com/google/gson/stream/JsonWriter", "HTML_SAFE_REPLACEMENT_CHARS", "[Ljava/lang/String;")?.r();
s1i = 39i32;
s2a = Some(rt.intern("\\u0027"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/stream/JsonWriter",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Closeable", "java/io/Flushable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/io/Writer;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setIndent", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFormattingStyle", descriptor: "(Lcom/google/gson/FormattingStyle;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFormattingStyle", descriptor: "()Lcom/google/gson/FormattingStyle;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLenient", descriptor: "(Z)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isLenient", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setStrictness", descriptor: "(Lcom/google/gson/Strictness;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStrictness", descriptor: "()Lcom/google/gson/Strictness;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setHtmlSafe", descriptor: "(Z)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isHtmlSafe", descriptor: "()Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setSerializeNulls", descriptor: "(Z)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSerializeNulls", descriptor: "()Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginArray", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endArray", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginObject", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endObject", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "openScope", descriptor: "(IC)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closeScope", descriptor: "(IIC)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "push", descriptor: "(I)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()I", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceTop", descriptor: "(I)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "name", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeDeferredName", descriptor: "()V", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Z)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/Boolean;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(F)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(D)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(J)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "(Ljava/lang/Number;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nullValue", descriptor: "()Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "jsonValue", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "flush", descriptor: "()V", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "close", descriptor: "()V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "alwaysCreatesValidJsonNumber", descriptor: "(Ljava/lang/Class;)Z", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<+Ljava/lang/Number;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "string", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newline", descriptor: "()V", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beforeName", descriptor: "()V", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beforeValue", descriptor: "()V", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "VALID_JSON_NUMBER_PATTERN", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "REPLACEMENT_CHARS", descriptor: "[Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "HTML_SAFE_REPLACEMENT_CHARS", descriptor: "[Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "out", descriptor: "Ljava/io/Writer;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "stack", descriptor: "[I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "stackSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "formattingStyle", descriptor: "Lcom/google/gson/FormattingStyle;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "formattedColon", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "formattedComma", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "usesEmptyNewlineAndIndent", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "strictness", descriptor: "Lcom/google/gson/Strictness;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "htmlSafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "deferredName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "serializeNulls", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
