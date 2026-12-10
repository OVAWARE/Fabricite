#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c333::m1, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
if s0i <= 0 { pc = 23; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/EnumSet", "copyOf", "(Ljava/util/Collection;)Ljava/util/EnumSet;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "options", &s0a, Value::R(s1a.clone()))?;
pc = 36; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION", "semiColonRequired", "Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;")?.r();
s1a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/EnumSet", "copyOf", "(Ljava/util/Collection;)Ljava/util/EnumSet;", &[Value::R(s1a.clone())])?.r();
rt.put_field("org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "options", &s0a, Value::R(s1a.clone()))?;
pc = 36; continue 'run;
}
36 => {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "options", "Ljava/util/EnumSet;", &s0a)?.r();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "options", "Ljava/util/EnumSet;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/EnumSet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = 1i32;
pc = 23; continue 'run;
}
22 => {
s0i = 0i32;
pc = 23; continue 'run;
}
23 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 38i32;
if s0i != s1i { pc = 312; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
s1i = l4i;
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
if s0i >= s1i { pc = 312; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 35i32;
if s0i != s1i { pc = 312; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = l2i;
s1i = 2i32;
s0i = s0i.wrapping_add(s1i);
l5i = s0i;
s0i = 0i32;
l6i = s0i;
s0a = l1a.clone();
s1i = l5i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l7i = s0i;
s0i = l7i;
s1i = 120i32;
if s0i == s1i { pc = 74; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = l7i;
s1i = 88i32;
if s0i != s1i { pc = 89; continue 'run; }
pc = 74; continue 'run;
}
74 => {
l5i = l5i.wrapping_add(1i32);
s0i = 1i32;
l6i = s0i;
s0i = l5i;
s1i = l4i;
if s0i != s1i { pc = 89; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
89 => {
s0i = l5i;
l8i = s0i;
pc = 93; continue 'run;
}
93 => {
s0i = l8i;
s1i = l4i;
if s0i >= s1i { pc = 120; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l1a.clone();
s1i = l8i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("org/apache/commons/lang3/CharUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c19::m9, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 120; continue 'run; }
pc = 114; continue 'run;
}
114 => {
l8i = l8i.wrapping_add(1i32);
pc = 93; continue 'run;
}
120 => {
s0i = l8i;
s1i = l4i;
if s0i == s1i { pc = 144; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = l1a.clone();
s1i = l8i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 59i32;
if s0i != s1i { pc = 144; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0i = 1i32;
pc = 145; continue 'run;
}
144 => {
s0i = 0i32;
pc = 145; continue 'run;
}
145 => {
l9i = s0i;
s0i = l9i;
if s0i != 0 { pc = 184; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = l0a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION", "semiColonRequired", "Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;")?.r();
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "isSet", "(Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 164; continue 'run; }
pc = 162; continue 'run;
}
162 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
164 => {
s0a = l0a.clone();
s1a = rt.get_static("org/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION", "errorIfNoSemiColon", "Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;")?.r();
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/NumericEntityUnescaper", "isSet", "(Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 184; continue 'run; }
pc = 174; continue 'run;
}
174 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Semi-colon required at end of numeric entity"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
184 => {
s0i = l6i;
if s0i == 0 { pc = 214; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0a = l1a.clone();
s1i = l5i;
s2i = l8i;
s0a = match rt.invoke(Call::Interface, "java/lang/CharSequence", "subSequence", "(II)Ljava/lang/CharSequence;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 16i32;
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l10i = s0i;
pc = 236; continue 'run;
}
214 => {
s0a = l1a.clone();
s1i = l5i;
s2i = l8i;
s0a = match rt.invoke(Call::Interface, "java/lang/CharSequence", "subSequence", "(II)Ljava/lang/CharSequence;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 10i32;
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l10i = s0i;
pc = 236; continue 'run;
}
236 => {
pc = 243; continue 'run;
}
239 => {
l11a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
243 => {
s0i = l10i;
s1i = 65535i32;
if s0i <= s1i { pc = 276; continue 'run; }
pc = 250; continue 'run;
}
250 => {
s0i = l10i;
s0a = rt.invoke(Call::Static, "java/lang/Character", "toChars", "(I)[C", &[Value::I(s0i)])?.r();
l11a = s0a.take();
s0a = l3a.clone();
s1a = l11a.clone();
s2i = 0i32;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s1a = l11a.clone();
s2i = 1i32;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 282; continue 'run;
}
276 => {
s0a = l3a.clone();
s1i = l10i;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 282; continue 'run;
}
282 => {
s0i = 2i32;
s1i = l8i;
s0i = s0i.wrapping_add(s1i);
s1i = l5i;
s0i = s0i.wrapping_sub(s1i);
s1i = l6i;
if s1i == 0 { pc = 298; continue 'run; }
pc = 294; continue 'run;
}
294 => {
s1i = 1i32;
pc = 299; continue 'run;
}
298 => {
s1i = 0i32;
pc = 299; continue 'run;
}
299 => {
s0i = s0i.wrapping_add(s1i);
s1i = l9i;
if s1i == 0 { pc = 309; continue 'run; }
pc = 305; continue 'run;
}
305 => {
s1i = 1i32;
pc = 310; continue 'run;
}
309 => {
s1i = 0i32;
pc = 310; continue 'run;
}
310 => {
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
312 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 239; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/NumericEntityUnescaper",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSet", descriptor: "(Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "options", descriptor: "Ljava/util/EnumSet;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/EnumSet<Lorg/apache/commons/lang3/text/translate/NumericEntityUnescaper$OPTION;>;"), annotations: &[] } }],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
