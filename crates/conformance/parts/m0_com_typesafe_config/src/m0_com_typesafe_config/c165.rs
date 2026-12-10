#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "input", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "allowComments", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "buffer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s2a)?.i();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "START", "Lcom/typesafe/config/impl/Token;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = rt.new_object("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver")?;
s2a = s1a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c164::m0, &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "whitespaceSaver", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "buffer", "Ljava/util/LinkedList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "input", "Ljava/io/Reader;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Virtual, "java/io/Reader", "read", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
18 => {
l1a = s0a.take();
s0a = rt.new_object("com/typesafe/config/ConfigException$IO")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s2a)?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("read error: "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "java/io/IOException", "getMessage", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c7::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
54 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "buffer", "Ljava/util/LinkedList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/LinkedList", "pop", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 18; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "buffer", "Ljava/util/LinkedList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i <= s1i { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("bug: putBack() three times, undesirable look-ahead"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "buffer", "Ljava/util/LinkedList;", &s0a)?.r();
s1i = l1i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
rt.invoke(Call::Virtual, "java/util/LinkedList", "push", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m5, &[Value::I(s0i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 10i32;
if s0i == s1i { pc = 17; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l0i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m5, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 17; continue 'run; }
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

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = -1i32;
if s0i != s1i { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "allowComments", "Z", &s0a)?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 35i32;
if s0i != s1i { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
22 => {
s0i = l1i;
s1i = 47i32;
if s0i != s1i { pc = 48; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l2i;
s1i = 47i32;
if s0i != s1i { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
46 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
48 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
50 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
12 => {
s0i = l2i;
s0i = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m4, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "add", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 0; continue 'run;
}
27 => {
s0i = l2i;
return Ok(Value::I(s0i));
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern(""));
s2a = l1a.clone();
s3a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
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
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = l3i;
s4a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = l3i;
s4a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())]))?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = 0i32;
s4a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("internal error, creating bad ProblemException"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
s0a = rt.new_object("com/typesafe/config/impl/Tokenizer$ProblemException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
s5i = l3i;
s6a = l4a.clone();
s2a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m19, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::R(s6a.clone())]))?.r();
rt.enter(crate::m0_com_typesafe_config::c163::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = Some(rt.intern(""));
s2a = l1a.clone();
s3a = None;
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0i = l1i;
s1i = 47i32;
if s0i != s1i { pc = 31; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 47i32;
if s0i == s1i { pc = 29; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("called pullComment but // not seen"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
29 => {
s0i = 1i32;
l2i = s0i;
pc = 31; continue 'run;
}
31 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s1i = -1i32;
if s0i == s1i { pc = 58; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0i = l4i;
s1i = 10i32;
if s0i != s1i { pc = 92; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1i = l4i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l2i;
if s0i == 0 { pc = 80; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
80 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m21, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
92 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 39; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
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
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
l1a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 18; continue 'run;
}
18 => {
s0i = l3i;
s1i = -1i32;
if s0i != s1i { pc = 26; continue 'run; }
pc = 23; continue 'run;
}
23 => {
pc = 151; continue 'run;
}
26 => {
s0a = Some(rt.intern("$\"{}[]:=,+#`^?!@*&\\"));
s1i = l3i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i < 0 { pc = 38; continue 'run; }
pc = 35; continue 'run;
}
35 => {
pc = 151; continue 'run;
}
38 => {
s0i = l3i;
s0i = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m3, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 45; continue 'run;
}
45 => {
pc = 151; continue 'run;
}
48 => {
s0a = l0a.clone();
s1i = l3i;
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m5, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 56; continue 'run;
}
56 => {
pc = 151; continue 'run;
}
59 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 4i32;
if s0i != s1i { pc = 113; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = Some(rt.intern("true"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 95; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m32, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
95 => {
s0a = l4a.clone();
s1a = Some(rt.intern("null"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 110; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m31, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
110 => {
pc = 143; continue 'run;
}
113 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 5i32;
if s0i != s1i { pc = 143; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = Some(rt.intern("false"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 143; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m32, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
143 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 18; continue 'run;
}
151 => {
s0a = l0a.clone();
s1i = l3i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 22; continue 'run;
}
22 => {
s0i = l4i;
s1i = -1i32;
if s0i == s1i { pc = 77; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = Some(rt.intern("0123456789eE+-."));
s1i = l4i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i < 0 { pc = 77; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = l4i;
s1i = 46i32;
if s0i == s1i { pc = 59; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0i = l4i;
s1i = 101i32;
if s0i == s1i { pc = 59; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = l4i;
s1i = 69i32;
if s0i != s1i { pc = 61; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 1i32;
l3i = s0i;
pc = 61; continue 'run;
}
61 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 22; continue 'run;
}
77 => {
s0a = l0a.clone();
s1i = l4i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 108; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l5a.clone();
s1d = match rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.d();
s2a = l5a.clone();
s0a = match rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m29, &[Value::R(s0a.clone()), Value::D(s1d), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
108 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l5a.clone();
s1j = match rt.invoke(Call::Static, "java/lang/Long", "parseLong", "(Ljava/lang/String;)J", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
s2a = l5a.clone();
s0a = match rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m30, &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
123 => {
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toCharArray", "()[C", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
s0i = rt.array_length(&s0a)?;
l8i = s0i;
s0i = 0i32;
l9i = s0i;
pc = 140; continue 'run;
}
140 => {
s0i = l9i;
s1i = l8i;
if s0i >= s1i { pc = 209; continue 'run; }
pc = 147; continue 'run;
}
147 => {
s0a = l7a.clone();
s1i = l9i;
s0i = rt.array_load(&s0a, s1i)?.i();
l10i = s0i;
s0a = Some(rt.intern("$\"{}[]:=,+#`^?!@*&\\"));
s1i = l10i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i < 0 { pc = 203; continue 'run; }
pc = 164; continue 'run;
}
164 => {
s0a = l0a.clone();
s1i = l10i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Reserved character '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l10i;
s3a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s3i)]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' is not allowed outside quotes"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
203 => {
l9i = l9i.wrapping_add(1i32);
pc = 140; continue 'run;
}
209 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m22, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 123; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 123; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = -1i32;
if s0i != s1i { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1a = Some(rt.intern("End of input but backslash in string had nothing after it"));
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l2a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = l3i;
pc = match s0i { 34i32 => 112, 47i32 => 132, 92i32 => 122, 98i32 => 142, 102i32 => 152, 110i32 => 162, 114i32 => 172, 116i32 => 182, 117i32 => 192, _ => 300 }; continue 'run;
}
112 => {
s0a = l1a.clone();
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
122 => {
s0a = l1a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
132 => {
s0a = l1a.clone();
s1i = 47i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
142 => {
s0a = l1a.clone();
s1i = 8i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
152 => {
s0a = l1a.clone();
s1i = 12i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
162 => {
s0a = l1a.clone();
s1i = 10i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
172 => {
s0a = l1a.clone();
s1i = 13i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
182 => {
s0a = l1a.clone();
s1i = 9i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 325; continue 'run;
}
192 => {
s0i = 4i32;
s0a = rt.new_array(b'C', s0i)?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 200; continue 'run;
}
200 => {
s0i = l5i;
s1i = 4i32;
if s0i >= s1i { pc = 239; continue 'run; }
pc = 206; continue 'run;
}
206 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l6i = s0i;
s0i = l6i;
s1i = -1i32;
if s0i != s1i { pc = 225; continue 'run; }
pc = 218; continue 'run;
}
218 => {
s0a = l0a.clone();
s1a = Some(rt.intern("End of input but expecting 4 hex digits for \\uXXXX escape"));
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
225 => {
s0a = l4a.clone();
s1i = l5i;
s2i = l6i;
s2i = (s2i as u16) as i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
l5i = l5i.wrapping_add(1i32);
pc = 200; continue 'run;
}
239 => {
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([C)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l5a.clone();
s2i = 16i32;
s1i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 297; continue 'run;
}
272 => {
l6a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s2a = Some(rt.intern("Malformed hex digits after \\u escape in string: '%s'"));
s3i = 1i32;
s3a = rt.new_ref_array("java/lang/Object", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6a = l5a.clone();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s2a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
297 => {
pc = 325; continue 'run;
}
300 => {
s0a = l0a.clone();
s1i = l3i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = Some(rt.intern("backslash followed by '%s', this is not a valid escape sequence (quoted strings use JSON escaping, so use double-backslash \\\\ for literal backslash)"));
s3i = 1i32;
s3a = rt.new_ref_array("java/lang/Object", s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6i = l3i;
s6a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s6i)]))?.r();
rt.array_store(&s4a, s5i, Value::R(s6a.clone()))?;
s2a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
325 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 272; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s1i = 34i32;
if s0i != s1i { pc = 21; continue 'run; }
pc = 15; continue 'run;
}
15 => {
l3i = l3i.wrapping_add(1i32);
pc = 92; continue 'run;
}
21 => {
s0i = l3i;
s1i = 3i32;
if s0i < s1i { pc = 45; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 3i32;
s1i = s1i.wrapping_sub(s2i);
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setLength", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l4i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 109; continue 'run;
}
45 => {
s0i = 0i32;
l3i = s0i;
s0i = l4i;
s1i = -1i32;
if s0i != s1i { pc = 60; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s1a = Some(rt.intern("End of input but triple-quoted string was still open"));
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
60 => {
s0i = l4i;
s1i = 10i32;
if s0i != s1i { pc = 92; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s2a)?.i();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", &s0a, Value::R(s1a.clone()))?;
pc = 92; continue 'run;
}
92 => {
s0a = l1a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l2a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 2; continue 'run;
}
109 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = -1i32;
if s0i != s1i { pc = 40; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s1a = Some(rt.intern("End of input but string quote was still open"));
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
s0i = l3i;
s1i = 92i32;
if s0i != s1i { pc = 55; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c165::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 125; continue 'run;
}
55 => {
s0i = l3i;
s1i = 34i32;
if s0i != s1i { pc = 70; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 128; continue 'run;
}
70 => {
s0i = l3i;
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m2, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0a = l0a.clone();
s1i = l3i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("JSON does not allow unescaped "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l3i;
s3a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s3i)]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" in quoted strings, use a backslash escape"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
113 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 125; continue 'run;
}
125 => {
pc = 23; continue 'run;
}
128 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 166; continue 'run; }
pc = 135; continue 'run;
}
135 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = 34i32;
if s0i != s1i { pc = 161; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "appendCodePoint", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c165::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 166; continue 'run;
}
161 => {
s0a = l0a.clone();
s1i = l3i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 166; continue 'run;
}
166 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m27, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s1i = 61i32;
if s0i == s1i { pc = 48; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1i = l1i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("'+' not followed by =, '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s3a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s3i)]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' not allowed after '+'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "PLUS_EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 123i32;
if s0i == s1i { pc = 53; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s1i = l2i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("'$' not followed by {, '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s3a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s3i)]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' not allowed after '$'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
53 => {
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m1, &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = 63i32;
if s0i != s1i { pc = 71; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0i = 1i32;
l3i = s0i;
pc = 76; continue 'run;
}
71 => {
s0a = l0a.clone();
s1i = l2i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 76; continue 'run;
}
76 => {
s0a = rt.new_object("com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c164::m0, &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
pc = 94; continue 'run;
}
94 => {
s0a = l0a.clone();
s1a = l4a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m24, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 113; continue 'run; }
pc = 110; continue 'run;
}
110 => {
pc = 170; continue 'run;
}
113 => {
s0a = l6a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 128; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l1a.clone();
s1a = Some(rt.intern("Substitution ${ was not closed with a }"));
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
128 => {
s0a = l4a.clone();
s1a = l6a.clone();
s2a = l1a.clone();
s3a = l0a.clone();
s3i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s3a)?.i();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "check", "(Lcom/typesafe/config/impl/Token;Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 157; continue 'run; }
pc = 147; continue 'run;
}
147 => {
s0a = l5a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 157; continue 'run;
}
157 => {
s0a = l5a.clone();
s1a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 94; continue 'run;
}
170 => {
s0a = l1a.clone();
s1i = l3i;
s2a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m24, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0i = l2i;
s1i = 10i32;
if s0i != s1i { pc = 56; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s0a = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m18, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s2a)?.i();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineOrigin", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
56 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.enter(crate::m0_com_typesafe_config::c165::m5, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 73; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m16, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
pc = 317; continue 'run;
}
73 => {
s0i = l2i;
pc = match s0i { 34i32 => 164, 36i32 => 172, 43i32 => 229, 44i32 => 187, 58i32 => 180, 61i32 => 194, 91i32 => 215, 93i32 => 222, 123i32 => 201, 125i32 => 208, _ => 237 }; continue 'run;
}
164 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m21, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
172 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m23, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
180 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "COLON", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
187 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "COMMA", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
194 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
201 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
208 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_CURLY", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
215 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "OPEN_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
222 => {
s0a = rt.get_static("com/typesafe/config/impl/Tokens", "CLOSE_SQUARE", "Lcom/typesafe/config/impl/Token;")?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
229 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m22, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 239; continue 'run;
}
237 => {
s0a = None;
l3a = s0a.take();
pc = 239; continue 'run;
}
239 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 317; continue 'run; }
pc = 243; continue 'run;
}
243 => {
s0a = Some(rt.intern("0123456789-"));
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i < 0 { pc = 261; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m18, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
pc = 317; continue 'run;
}
261 => {
s0a = Some(rt.intern("$\"{}[]:=,+#`^?!@*&\\"));
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i < 0 { pc = 307; continue 'run; }
pc = 270; continue 'run;
}
270 => {
s0a = l0a.clone();
s1i = l2i;
s1a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s1i)]))?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Reserved character '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s3a = rt.init("com/typesafe/config/impl/Tokenizer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c166::m4, &[Value::I(s3i)]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' is not allowed outside quotes"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3i = 1i32;
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
307 => {
s0a = l0a.clone();
s1i = l2i;
rt.enter(crate::m0_com_typesafe_config::c165::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m17, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 317; continue 'run;
}
317 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 331; continue 'run; }
pc = 321; continue 'run;
}
321 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("bug: failed to generate next token"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
331 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m15, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m12, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m1, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
23 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "whitespaceSaver", "Lcom/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver;", &s1a)?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c165::m24, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "whitespaceSaver", "Lcom/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "lineNumber", "I", &s3a)?.i();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver", "check", "(Lcom/typesafe/config/impl/Token;Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 41; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Queue", "remove", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Token")?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "END", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 76; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
match rt.enter(crate::m0_com_typesafe_config::c165::m26, &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 54; continue 'run;
}
39 => {
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Tokenizer$ProblemException", "problem", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 54; continue 'run;
}
54 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Tokenizer$TokenIterator", "tokens", "Ljava/util/Queue;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Queue", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("bug: tokens queue should not be empty here"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
76 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/impl/Tokenizer$ProblemException") { s0a = Some(thrown.0); pc = 39; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Does not make sense to remove items from token stream"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Tokenizer$TokenIterator", "next", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m25, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.init("com/typesafe/config/impl/Tokenizer$TokenIterator").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c165::m15, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Tokenizer$TokenIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Iterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/io/Reader;Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextCharRaw", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putBack", descriptor: "(I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWhitespace", descriptor: "(I)Z", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWhitespaceNotNewline", descriptor: "(I)Z", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startOfComment", descriptor: "(I)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextCharAfterWhitespace", descriptor: "(Lcom/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver;)I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Ljava/lang/String;Ljava/lang/String;Z)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Ljava/lang/String;Ljava/lang/String;ZLjava/lang/Throwable;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Ljava/lang/String;Ljava/lang/Throwable;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;Ljava/lang/String;ZLjava/lang/Throwable;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "problem", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/Tokenizer$ProblemException;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lineOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullComment", descriptor: "(I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullUnquotedText", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullNumber", descriptor: "(I)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullEscapeSequence", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendTripleQuotedString", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullQuotedString", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullPlusEquals", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullSubstitution", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pullNextToken", descriptor: "(Lcom/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver;)Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isSimpleValue", descriptor: "(Lcom/typesafe/config/impl/Token;)Z", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "queueNextToken", descriptor: "()V", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/typesafe/config/impl/Token;)Z", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/typesafe/config/ConfigOrigin;I)Lcom/typesafe/config/ConfigOrigin;", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "origin", descriptor: "Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "input", descriptor: "Ljava/io/Reader;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "buffer", descriptor: "Ljava/util/LinkedList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/LinkedList<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "lineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "lineOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "tokens", descriptor: "Ljava/util/Queue;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Queue<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] } }, FieldInfo { name: "whitespaceSaver", descriptor: "Lcom/typesafe/config/impl/Tokenizer$TokenIterator$WhitespaceSaver;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "allowComments", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "firstNumberChars", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("0123456789-")), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "numberChars", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("0123456789eE+-.")), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "notInUnquotedText", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("$\"{}[]:=,+#`^?!@*&\\")), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] },
    record: &[],
};
