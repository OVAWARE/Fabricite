#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = Some(rt.intern("expecting a close parentheses ')' here, not: "));
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "ExpectingClosingParenthesisError", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/Stack")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/Stack", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "buffer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "tokens", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "buffer", "Ljava/util/Stack;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Stack", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "tokens", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Token")?;
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "buffer", "Ljava/util/Stack;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "pop", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Token")?;
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m1, &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 75; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/ConfigDocumentParser$ParseContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c58::m14, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 61; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Token not allowed in valid JSON: '"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s2a.clone())]))?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("'"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
61 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 75; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Substitutions (${} syntax) not allowed in JSON"));
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
75 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m14, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/ConfigDocumentParser$ParseContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c58::m14, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 102; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "lineNumber", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
pc = 102; continue 'run;
}
61 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m10, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeComment")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c79::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 102; continue 'run;
}
86 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "lineNumber", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i < 0 { pc = 100; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
pc = 100; continue 'run;
}
100 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
102 => {
pc = 0; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "buffer", "Ljava/util/Stack;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 47; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COMMA", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 40; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = 1i32;
return Ok(Value::I(s0i));
}
40 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 0i32;
return Ok(Value::I(s0i));
}
47 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 54; continue 'run;
}
54 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m14, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 68; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/ConfigDocumentParser$ParseContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c58::m14, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
86 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m10, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 111; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeComment")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c79::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
111 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 148; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0i = 1i32;
l2i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
148 => {
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COMMA", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 172; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = 1i32;
return Ok(Value::I(s0i));
}
172 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = l2i;
return Ok(Value::I(s0i));
}
179 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 54; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = None;
l5a = s0a.take();
s0a = l4a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m14, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l2a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 29; continue 'run;
}
63 => {
s0a = l4a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 103; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l4a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 103; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l4a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 103; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l4a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 103; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l4a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 145; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0a = l0a.clone();
s1a = l4a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
l3i = l3i.wrapping_add(1i32);
s0a = l5a.clone();
if s0a.is_some() { pc = 129; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("no value"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
129 => {
s0a = l2a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 29; continue 'run;
}
145 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = l3i;
s1i = 2i32;
if s0i >= s1i { pc = 251; continue 'run; }
pc = 156; continue 'run;
}
156 => {
s0a = None;
l5a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 165; continue 'run;
}
165 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 248; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l7a = s0a.take();
s0a = l7a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigNodeValue"));
if s0i == 0 { pc = 205; continue 'run; }
pc = 195; continue 'run;
}
195 => {
s0a = l7a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNodeValue")?;
l5a = s0a.take();
pc = 245; continue 'run;
}
205 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 222; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0a = l1a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 245; continue 'run;
}
222 => {
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l7a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigNode", "tokens", "()Ljava/util/Collection;", &[Value::R(s3a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s2i = 0i32;
s1a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/Token")?;
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 245; continue 'run;
}
245 => {
pc = 165; continue 'run;
}
248 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
251 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
pc = 259; continue 'run;
}
259 => {
s0i = l5i;
if s0i < 0 { pc = 305; continue 'run; }
pc = 264; continue 'run;
}
264 => {
s0a = l2a.clone();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 305; continue 'run; }
pc = 276; continue 'run;
}
276 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5i = l5i.wrapping_add(-1i32);
pc = 259; continue 'run;
}
305 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeConcatenation")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c81::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$Parse")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", "I", &s3a)?.i();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c11::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", "I", &s2a)?.i();
if s2i <= 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s2i = 1i32;
pc = 14; continue 'run;
}
13 => {
s2i = 0i32;
pc = 14; continue 'run;
}
14 => {
s3a = l1a.clone();
s4a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "render", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 12; continue 'run;
}
11 => {
s0a = None;
pc = 12; continue 'run;
}
12 => {
l5a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 67; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" (if you intended '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' to be part of a value, instead of a key, try adding double quotes around the whole value"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 150; continue 'run;
}
67 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
70 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 119; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" (if you intended "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" to be part of the value for '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("', try enclosing the value in double quotes"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 150; continue 'run;
}
119 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" (if you intended "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" to be part of a key or string value, try enclosing the key or value in double quotes"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 150; continue 'run;
}
150 => {
s0i = l2i;
if s0i == 0 { pc = 175; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", or you may be able to rename the file .properties rather than .conf)"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
175 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", "I", &s0a)?.i();
l3i = s0i;
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 28; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeSimpleValue")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c87::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
pc = 103; continue 'run;
}
40 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 56; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m18, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 103; continue 'run;
}
56 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 71; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m19, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 103; continue 'run;
}
71 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Expecting a value but got wrong token: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
103 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", "I", &s0a)?.i();
s1i = l3i;
if s0i == s1i { pc = 121; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Bug in config parser: unbalanced equals count"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
121 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 70; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", "I", &s2a)?.i();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
46 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Expecting close brace } or a field name here, got "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
l3a = s0a.take();
pc = 80; continue 'run;
}
80 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 94; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 80; continue 'run;
}
110 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 143; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("expecting a close parentheses ')' here, not: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
143 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "lineNumber", "I", &s2a)?.i();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
s1a = Some(rt.intern("include"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = 1i32;
pc = 24; continue 'run;
}
23 => {
s0i = 0i32;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 45; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m5, &[Value::I(s0i)]))?.i();
if s0i != 0 { pc = 39; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
39 => {
l2i = l2i.wrapping_add(1i32);
pc = 16; continue 'run;
}
45 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 23; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COLON", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
23 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COLON", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "PLUS_EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 48; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
pc = 49; continue 'run;
}
48 => {
s0i = 0i32;
pc = 49; continue 'run;
}
49 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 146; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = Some(rt.intern("required("));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 134; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s1a = Some(rt.intern("required\\("));
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replaceFirst", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 58; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 58; continue 'run;
}
58 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 107; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
s1a = Some(rt.intern(")"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 107; continue 'run; }
pc = 104; continue 'run;
}
104 => {
pc = 131; continue 'run;
}
107 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("expecting a close parentheses ')' here, not: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
131 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
134 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
146 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 312; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = Some(rt.intern("url("));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigIncludeKind", "URL", "Lcom/typesafe/config/impl/ConfigIncludeKind;")?.r();
l5a = s0a.take();
s0a = Some(rt.intern("url("));
l6a = s0a.take();
pc = 109; continue 'run;
}
41 => {
s0a = l4a.clone();
s1a = Some(rt.intern("file("));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigIncludeKind", "FILE", "Lcom/typesafe/config/impl/ConfigIncludeKind;")?.r();
l5a = s0a.take();
s0a = Some(rt.intern("file("));
l6a = s0a.take();
pc = 109; continue 'run;
}
63 => {
s0a = l4a.clone();
s1a = Some(rt.intern("classpath("));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 85; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = rt.get_static("com/typesafe/config/impl/ConfigIncludeKind", "CLASSPATH", "Lcom/typesafe/config/impl/ConfigIncludeKind;")?.r();
l5a = s0a.take();
s0a = Some(rt.intern("classpath("));
l6a = s0a.take();
pc = 109; continue 'run;
}
85 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("expecting include parameter to be quoted filename, file(), classpath(), or url(). No spaces are allowed before the open paren. Not expecting: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
109 => {
s0a = l4a.clone();
s1a = Some(rt.intern("[^(]*\\("));
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replaceFirst", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 141; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l7a.clone();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 141; continue 'run;
}
141 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 204; continue 'run; }
pc = 170; continue 'run;
}
170 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("expecting include "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(") parameter to be a quoted string, rather than: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
204 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSimpleValue")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c87::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 276; continue 'run; }
pc = 230; continue 'run;
}
230 => {
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
s1a = Some(rt.intern(")"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 276; continue 'run; }
pc = 242; continue 'run;
}
242 => {
s0a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m13, &[Value::R(s0a.clone())]))?.r();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 273; continue 'run; }
pc = 260; continue 'run;
}
260 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l8a.clone();
s1a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 273; continue 'run;
}
273 => {
pc = 300; continue 'run;
}
276 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("expecting a close parentheses ')' here, not: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
300 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeInclude")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l5a.clone();
s4i = l2i;
rt.enter(crate::m0_com_typesafe_config::c83::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
312 => {
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 348; continue 'run; }
pc = 322; continue 'run;
}
322 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSimpleValue")?;
s2a = s1a.clone(); 
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c87::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeInclude")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.get_static("com/typesafe/config/impl/ConfigIncludeKind", "HEURISTIC", "Lcom/typesafe/config/impl/ConfigIncludeKind;")?.r();
s4i = l2i;
rt.enter(crate::m0_com_typesafe_config::c83::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
348 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("include keyword is not followed by a quoted string, but by: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0a = None;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l7a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 45; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l5a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1a = l5a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 130; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 91; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0i = l2i;
if s0i == 0 { pc = 91; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l8a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern("expecting a field name after a comma, got a close brace } instead"));
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
91 => {
s0i = l1i;
if s0i != 0 { pc = 111; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l8a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern("unbalanced close brace '}' with no open brace"));
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
111 => {
s0a = l5a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 738; continue 'run;
}
130 => {
s0a = l8a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 151; continue 'run; }
pc = 138; continue 'run;
}
138 => {
s0i = l1i;
if s0i != 0 { pc = 151; continue 'run; }
pc = 142; continue 'run;
}
142 => {
s0a = l0a.clone();
s1a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 738; continue 'run;
}
151 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 210; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l8a.clone();
s0i = rt.init("com/typesafe/config/impl/ConfigDocumentParser$ParseContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c58::m13, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 210; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l9a = s0a.take();
s0a = l9a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
s1a = l0a.clone();
s2a = l9a.clone();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m16, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = 0i32;
l2i = s0i;
pc = 569; continue 'run;
}
210 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = l8a.clone();
l9a = s0a.take();
s0a = l0a.clone();
s1a = l9a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l10a = s0a.take();
s0a = l6a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l6a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
s0i = 0i32;
l12i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 279; continue 'run; }
pc = 260; continue 'run;
}
260 => {
s0a = l11a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 279; continue 'run; }
pc = 268; continue 'run;
}
268 => {
s0a = l0a.clone();
s1a = l11a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l13a = s0a.take();
pc = 396; continue 'run;
}
279 => {
s0a = l0a.clone();
s1a = l11a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c58::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 335; continue 'run; }
pc = 288; continue 'run;
}
288 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l11a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Key '"));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l10a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodePath", "render", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern("' may not be followed by token: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l11a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m9, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
335 => {
s0a = l6a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l11a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l11a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 371; continue 'run; }
pc = 358; continue 'run;
}
358 => {
s0i = 1i32;
l12i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", &s0a, Value::I(s1i))?;
pc = 371; continue 'run;
}
371 => {
s0a = l0a.clone();
s1a = l6a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l13a = s0a.take();
s0a = l13a.clone();
if s0a.is_some() { pc = 396; continue 'run; }
pc = 384; continue 'run;
}
384 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l6a.clone();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l13a = s0a.take();
pc = 396; continue 'run;
}
396 => {
s0a = l6a.clone();
s1a = l13a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = l12i;
if s0i == 0 { pc = 419; continue 'run; }
pc = 409; continue 'run;
}
409 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "equalsCount", &s0a, Value::I(s1i))?;
pc = 419; continue 'run;
}
419 => {
s0i = l12i;
l4i = s0i;
s0a = l10a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodePath", "value", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l14a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodePath", "value", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l15a = s0a.take();
s0a = l15a.clone();
if s0a.is_some() { pc = 520; continue 'run; }
pc = 448; continue 'run;
}
448 => {
s0a = l7a.clone();
s1a = l14a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/HashMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
l16a = s0a.take();
s0a = l16a.clone();
if s0a.is_none() { pc = 505; continue 'run; }
pc = 465; continue 'run;
}
465 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 505; continue 'run; }
pc = 475; continue 'run;
}
475 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("JSON does not allow duplicate fields: '"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l14a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("' was already seen"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
505 => {
s0a = l7a.clone();
s1a = l14a.clone();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HashMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 552; continue 'run;
}
520 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 540; continue 'run; }
pc = 530; continue 'run;
}
530 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("somehow got multi-element path in JSON mode"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
540 => {
s0a = l7a.clone();
s1a = l14a.clone();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HashMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 552; continue 'run;
}
552 => {
s0i = 0i32;
l2i = s0i;
s0a = l5a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeField")?;
s2a = s1a.clone(); 
s3a = l6a.clone();
rt.enter(crate::m0_com_typesafe_config::c82::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 569; continue 'run;
}
569 => {
s0a = l0a.clone();
s1a = l5a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c58::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 583; continue 'run; }
pc = 578; continue 'run;
}
578 => {
s0i = 1i32;
l2i = s0i;
pc = 735; continue 'run;
}
583 => {
s0a = l0a.clone();
s1a = l5a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 640; continue 'run; }
pc = 599; continue 'run;
}
599 => {
s0i = l1i;
if s0i != 0 { pc = 622; continue 'run; }
pc = 603; continue 'run;
}
603 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l3a.clone();
s3i = l4i;
s4a = l8a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = Some(rt.intern("unbalanced close brace '}' with no open brace"));
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m10, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
622 => {
s0a = l5a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 738; continue 'run;
}
640 => {
s0i = l1i;
if s0i == 0 { pc = 681; continue 'run; }
pc = 644; continue 'run;
}
644 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l3a.clone();
s3i = l4i;
s4a = l8a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("Expecting close brace } or a comma, got "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6a = l8a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m10, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
681 => {
s0a = l8a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 698; continue 'run; }
pc = 689; continue 'run;
}
689 => {
s0a = l0a.clone();
s1a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 738; continue 'run;
}
698 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l3a.clone();
s3i = l4i;
s4a = l8a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Token", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("Expecting end of input or a comma, got "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6a = l8a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s1a = rt.enter(crate::m0_com_typesafe_config::c58::m10, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
735 => {
pc = 45; continue 'run;
}
738 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeObject")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
rt.enter(crate::m0_com_typesafe_config::c84::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 42; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 165; continue 'run;
}
42 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 77; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeArray")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
77 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 112; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 112; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 112; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 112; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 127; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 165; continue 'run;
}
127 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("List should have ] or a first element after the open [, instead had token: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" (if you want "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" to be part of a string value, then double-quote it)"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
165 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c58::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 176; continue 'run; }
pc = 173; continue 'run;
}
173 => {
pc = 249; continue 'run;
}
176 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 211; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0a = l1a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigNodeSingleToken")?;
s2a = s1a.clone(); 
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c88::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeArray")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c78::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
211 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("List should have ended with ] or had a comma, instead had token: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" (if you want "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" to be part of a string value, then double-quote it)"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
249 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 268; continue 'run; }
pc = 259; continue 'run;
}
259 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 165; continue 'run;
}
268 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 309; continue 'run; }
pc = 281; continue 'run;
}
281 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 309; continue 'run; }
pc = 288; continue 'run;
}
288 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 309; continue 'run; }
pc = 295; continue 'run;
}
295 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 309; continue 'run; }
pc = 302; continue 'run;
}
302 => {
s0a = l2a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 324; continue 'run; }
pc = 309; continue 'run;
}
309 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 165; continue 'run;
}
324 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 349; continue 'run; }
pc = 334; continue 'run;
}
334 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 349; continue 'run; }
pc = 341; continue 'run;
}
341 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 165; continue 'run;
}
349 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("List should have had new element after a comma, instead had token: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" (if you want the comma or "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" to be part of a string value, then double-quote it)"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "START", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 23; continue 'run; }
pc = 20; continue 'run;
}
20 => {
pc = 50; continue 'run;
}
23 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("token stream did not begin with START, had "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 75; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 84; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 146; continue 'run;
}
84 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 132; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 108; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Empty document"));
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
108 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Document must have an object or array at root, unexpected token: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
132 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
l4i = s0i;
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m18, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
pc = 146; continue 'run;
}
146 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeObject"));
if s0i == 0 { pc = 173; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0i = l4i;
if s0i == 0 { pc = 173; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComplexValue")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComplexValue", "children", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
173 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 179; continue 'run;
}
179 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 233; continue 'run; }
pc = 192; continue 'run;
}
192 => {
s0i = l4i;
if s0i == 0 { pc = 220; continue 'run; }
pc = 197; continue 'run;
}
197 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeRoot")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/typesafe/config/impl/ConfigNodeObject")?;
s3a = s2a.clone(); 
s4a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c84::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s3a)?.r();
rt.enter(crate::m0_com_typesafe_config::c86::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
220 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNodeRoot")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s3a)?.r();
rt.enter(crate::m0_com_typesafe_config::c86::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
233 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Document has trailing tokens after first object or array: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c58::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigDocumentParser$ParseContext",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigSyntax;Lcom/typesafe/config/ConfigOrigin;Ljava/util/Iterator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/ConfigSyntax;Lcom/typesafe/config/ConfigOrigin;Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "popToken", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextToken", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextTokenCollectingWhitespace", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/Token;"), annotations: &[] }, default: None },
        MethodInfo { name: "putBack", descriptor: "(Lcom/typesafe/config/impl/Token;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkElementSeparator", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "consolidateValues", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/AbstractConfigNodeValue;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/AbstractConfigNodeValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseError", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigException;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseError", descriptor: "(Ljava/lang/String;Ljava/lang/Throwable;)Lcom/typesafe/config/ConfigException;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addQuoteSuggestion", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addQuoteSuggestion", descriptor: "(Lcom/typesafe/config/impl/Path;ZLjava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "(Lcom/typesafe/config/impl/Token;)Lcom/typesafe/config/impl/AbstractConfigNodeValue;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseKey", descriptor: "(Lcom/typesafe/config/impl/Token;)Lcom/typesafe/config/impl/ConfigNodePath;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isIncludeKeyword", descriptor: "(Lcom/typesafe/config/impl/Token;)Z", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isUnquotedWhitespace", descriptor: "(Lcom/typesafe/config/impl/Token;)Z", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isKeyValueSeparatorToken", descriptor: "(Lcom/typesafe/config/impl/Token;)Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseInclude", descriptor: "(Ljava/util/ArrayList;)Lcom/typesafe/config/impl/ConfigNodeInclude;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/ArrayList<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/ConfigNodeInclude;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseIncludeResource", descriptor: "(Ljava/util/ArrayList;Z)Lcom/typesafe/config/impl/ConfigNodeInclude;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/ArrayList<Lcom/typesafe/config/impl/AbstractConfigNode;>;Z)Lcom/typesafe/config/impl/ConfigNodeInclude;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseObject", descriptor: "(Z)Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseArray", descriptor: "()Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "()Lcom/typesafe/config/impl/ConfigNodeRoot;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseSingleValue", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigNodeValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "lineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "buffer", descriptor: "Ljava/util/Stack;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Stack<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] } }, FieldInfo { name: "tokens", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] } }, FieldInfo { name: "flavor", descriptor: "Lcom/typesafe/config/ConfigSyntax;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "baseOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "equalsCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "ExpectingClosingParenthesisError", descriptor: "Ljava/lang/String;", is_static: false, constant: Some(Constant::Str("expecting a close parentheses ')' here, not: ")), meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
