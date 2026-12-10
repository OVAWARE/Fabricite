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
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "startSequence", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "endSequence", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "lineIndentSequence", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "startSequence", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("org/spongepowered/configurate/loader/CommentHandlers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 32; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0i = rt.enter(crate::m1_org_spongepowered_configurate_core::c40::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 46; continue 'run;
}
46 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 70; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s0i = rt.enter(crate::m1_org_spongepowered_configurate_core::c40::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 62; continue 'run; }
pc = 59; continue 'run;
}
59 => {
pc = 70; continue 'run;
}
62 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 46; continue 'run;
}
70 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 91; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 91; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
91 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 103; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
103 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l3i = s0i;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "endSequence", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l2a.clone();
s3a = l0a.clone();
s3a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "endSequence", "Ljava/lang/String;", &s3a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(Ljava/lang/String;)I", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = Some(rt.intern(" "));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l2a.clone();
s1i = 0i32;
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l2a = s0a.take();
pc = 51; continue 'run;
}
51 => {
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
62 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "lineIndentSequence", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l2a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "lineIndentSequence", "Ljava/lang/String;", &s2a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 91; continue 'run;
}
91 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 114; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l2a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 32i32;
if s0i != s1i { pc = 114; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0a = l2a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 114; continue 'run;
}
114 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 128; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 128; continue 'run;
}
128 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = Some(rt.intern("\r"));
s3a = Some(rt.intern(""));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = Some(rt.intern("\n"));
s3a = Some(rt.intern(""));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = Some(rt.intern("\r\n"));
s3a = Some(rt.intern(""));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = l3i;
return Ok(Value::I(s0i));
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.invoke(Call::Static, "java/util/stream/Stream", "builder", "()Ljava/util/stream/Stream$Builder;", &[])?.r();
l2a = s0a.take();
s0i = 1i32;
l3i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 158; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l5a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 116; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 103; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "startSequence", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "endSequence", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "build", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
103 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "startSequence", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = 0i32;
l3i = s0i;
pc = 116; continue 'run;
}
116 => {
s0a = l2a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern(" "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "lineIndentSequence", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 14; continue 'run;
}
158 => {
s0a = l2a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern(" "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler", "endSequence", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "build", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c40::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/CommentHandlers$AbstractDelineatedHandler",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/loader/CommentHandler"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "extractHeader", descriptor: "(Ljava/io/BufferedReader;)Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "handleSingleLine", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/String;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toComment", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<Ljava/lang/String;>;)Ljava/util/stream/Stream<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Lorg/spongepowered/configurate/loader/CommentHandlers$1;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "startSequence", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "endSequence", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "lineIndentSequence", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/Immutable;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/Immutable;", values: &[] }] },
    record: &[],
};
