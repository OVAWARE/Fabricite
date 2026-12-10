#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m13, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = rt.new_object("java/io/StringReader")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/io/StringReader", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = match rt.get_static("com/typesafe/config/impl/PathParser", "apiOrigin", "Lcom/typesafe/config/ConfigOrigin;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s2a = match rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = l3a.clone();
s1a = match rt.get_static("com/typesafe/config/impl/PathParser", "apiOrigin", "Lcom/typesafe/config/ConfigOrigin;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = l0a.clone();
s0a = match rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Virtual, "java/io/StringReader", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
55 => {
l5a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Virtual, "java/io/StringReader", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 55; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
s3a = None;
s4a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = None;
s4a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
s3a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l4a.clone();
s4a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
l5a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodePath")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c85::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = rt.new_object("com/typesafe/config/impl/PathParser$Element")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern(""));
s4i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c122::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadPath")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = Some(rt.intern("Expecting a field name or path here, but got nothing"));
rt.enter(crate::m0_com_typesafe_config::c3::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 280; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Token")?;
l6a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 79; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l3a.clone();
s1a = l6a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 79; continue 'run;
}
79 => {
s0a = l6a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m14, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 90; continue 'run; }
pc = 87; continue 'run;
}
87 => {
pc = 48; continue 'run;
}
90 => {
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 126; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m2, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "transformToString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l5a.clone();
s1i = 1i32;
s2a = l8a.clone();
rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m10, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
pc = 277; continue 'run;
}
126 => {
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 137; continue 'run; }
pc = 134; continue 'run;
}
134 => {
pc = 277; continue 'run;
}
137 => {
s0a = l6a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 189; continue 'run; }
pc = 145; continue 'run;
}
145 => {
s0a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m2, &[Value::R(s0a.clone())]))?.r();
l8a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 179; continue 'run; }
pc = 156; continue 'run;
}
156 => {
s0a = l3a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l4a.clone();
s1a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
179 => {
s0a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "transformToString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 269; continue 'run;
}
189 => {
s0a = l6a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 234; continue 'run; }
pc = 197; continue 'run;
}
197 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 224; continue 'run; }
pc = 201; continue 'run;
}
201 => {
s0a = l3a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l4a.clone();
s1a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 224; continue 'run;
}
224 => {
s0a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
l7a = s0a.take();
pc = 269; continue 'run;
}
234 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadPath")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Token not allowed in path expression: "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l6a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern(" (you can double-quote this token if you really want it here)"));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c3::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
269 => {
s0a = l5a.clone();
s1i = 0i32;
s2a = l7a.clone();
rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m10, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
pc = 277; continue 'run;
}
277 => {
pc = 48; continue 'run;
}
280 => {
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 298; continue 'run;
}
298 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 367; continue 'run; }
pc = 308; continue 'run;
}
308 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/PathParser$Element")?;
l8a = s0a.take();
s0a = l8a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathParser$Element", "sb", "Ljava/lang/StringBuilder;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 351; continue 'run; }
pc = 331; continue 'run;
}
331 => {
s0a = l8a.clone();
s0i = rt.get_field("com/typesafe/config/impl/PathParser$Element", "canBeEmpty", "Z", &s0a)?.i();
if s0i != 0 { pc = 351; continue 'run; }
pc = 339; continue 'run;
}
339 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BadPath")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = Some(rt.intern("path has a leading, trailing, or two adjacent period '.' (use quoted \"\" empty string if you want an empty element)"));
rt.enter(crate::m0_com_typesafe_config::c3::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
351 => {
s0a = l6a.clone();
s1a = l8a.clone();
s1a = rt.get_field("com/typesafe/config/impl/PathParser$Element", "sb", "Ljava/lang/StringBuilder;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendKey", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 298; continue 'run;
}
367 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "tokenText", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = Some(rt.intern("."));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l2a.clone();
s1a = Some(rt.intern("\\."));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l3a.clone();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.array_length(&s0a)?;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 46; continue 'run;
}
46 => {
s0i = l7i;
s1i = l6i;
if s0i >= s1i { pc = 146; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 85; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l8a.clone();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 125; continue 'run;
}
85 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l8a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("\""));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l8a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("\""));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m27, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 125; continue 'run;
}
125 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = Some(rt.intern("."));
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l7i = l7i.wrapping_add(1i32);
pc = 46; continue 'run;
}
146 => {
s0a = l2a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 46i32;
if s0i == s1i { pc = 174; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l4a.clone();
s1a = l4a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 174; continue 'run;
}
174 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i == 0 { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = -1i32;
pc = 14; continue 'run;
}
8 => {
s0a = l2a.clone();
s1i = 46i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 14; continue 'run;
}
14 => {
l3i = s0i;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/PathParser$Element")?;
l4a = s0a.take();
s0i = l3i;
if s0i >= 0 { pc = 72; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathParser$Element", "sb", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = l1i;
if s0i == 0 { pc = 116; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathParser$Element", "sb", "Ljava/lang/StringBuilder;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 116; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l4a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/PathParser$Element", "canBeEmpty", &s0a, Value::I(s1i))?;
pc = 116; continue 'run;
}
72 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/PathParser$Element", "sb", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l2a.clone();
s2i = 0i32;
s3i = l3i;
s1a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.new_object("com/typesafe/config/impl/PathParser$Element")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern(""));
s4i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c122::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1i = 0i32;
s2a = l2a.clone();
s3i = l3i;
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m10, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
pc = 116; continue 'run;
}
116 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l1i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 46i32;
if s0i != s1i { pc = 28; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
28 => {
s0a = l0a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 46i32;
if s0i != s1i { pc = 42; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
42 => {
s0i = 0i32;
l3i = s0i;
pc = 44; continue 'run;
}
44 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 135; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0i = l4i;
s1i = 97i32;
if s0i < s1i { pc = 70; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0i = l4i;
s1i = 122i32;
if s0i <= s1i { pc = 91; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = l4i;
s1i = 65i32;
if s0i < s1i { pc = 84; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = l4i;
s1i = 90i32;
if s0i <= s1i { pc = 91; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0i = l4i;
s1i = 95i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0i = 0i32;
l1i = s0i;
pc = 129; continue 'run;
}
96 => {
s0i = l4i;
s1i = 46i32;
if s0i != s1i { pc = 114; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0i = l1i;
if s0i == 0 { pc = 109; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
109 => {
s0i = 1i32;
l1i = s0i;
pc = 129; continue 'run;
}
114 => {
s0i = l4i;
s1i = 45i32;
if s0i != s1i { pc = 127; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0i = l1i;
if s0i == 0 { pc = 129; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
127 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
129 => {
l3i = l3i.wrapping_add(1i32);
pc = 44; continue 'run;
}
135 => {
s0i = l1i;
if s0i == 0 { pc = 141; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
141 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 46i32;
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
l3i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s1a = None;
s2a = l1a.clone();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l3i;
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
s4i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?.r();
s3a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l5a = s0a.take();
s0i = l3i;
if s0i >= 0 { pc = 55; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
55 => {
s0a = l5a.clone();
s1a = l1a.clone();
s2i = l3i;
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m6, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = None;
s1a = l1a.clone();
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("path parameter"));
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("com/typesafe/config/impl/PathParser", "apiOrigin", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/PathParser",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parsePathNode", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/ConfigNodePath;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parsePathNode", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodePath;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parsePath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parsePathExpression", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/Path;"), annotations: &[] }, default: None },
        MethodInfo { name: "parsePathExpression", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/Path;"), annotations: &[] }, default: None },
        MethodInfo { name: "parsePathNodeExpression", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/ConfigNodePath;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/ConfigNodePath;"), annotations: &[] }, default: None },
        MethodInfo { name: "parsePathNodeExpression", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodePath;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodePath;"), annotations: &[] }, default: None },
        MethodInfo { name: "parsePathExpression", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Ljava/util/ArrayList;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Ljava/util/ArrayList<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/Path;"), annotations: &[] }, default: None },
        MethodInfo { name: "splitTokenOnPeriod", descriptor: "(Lcom/typesafe/config/impl/Token;Lcom/typesafe/config/ConfigSyntax;)Ljava/util/Collection;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/Token;Lcom/typesafe/config/ConfigSyntax;)Ljava/util/Collection<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addPathText", descriptor: "(Ljava/util/List;ZLjava/lang/String;)V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/PathParser$Element;>;ZLjava/lang/String;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "looksUnsafeForFastParser", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fastPathBuild", descriptor: "(Lcom/typesafe/config/impl/Path;Ljava/lang/String;I)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "speculativeFastParsePath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "apiOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: true, constant: None, meta: Meta { access: 0x8, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
