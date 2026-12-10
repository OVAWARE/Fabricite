#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Record", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("net/minecraft/nbt/StringTag", "value", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/io/DataInput", "readUnsignedShort", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "skipBytes", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("net/minecraft/nbt/StringTag", "EMPTY", "Lnet/minecraft/nbt/StringTag;")?.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = rt.new_object("net/minecraft/nbt/StringTag")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_server::c326::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/StringTag", "value", "Ljava/lang/String;", &s1a)?.r();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 36i32;
s1i = 2i32;
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/StringTag", "value", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 8i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/nbt/StringTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/StringTagVisitor")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c327::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "visitString", "(Lnet/minecraft/nbt/StringTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "build", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTag", "value", "Ljava/lang/String;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
rt.invoke(Call::Interface, "net/minecraft/nbt/TagVisitor", "visitString", "(Lnet/minecraft/nbt/StringTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(crate::m11_library_server::c326::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s1i = 32i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 0i32;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 149; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1i = l4i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0i = l5i;
s1i = 92i32;
if s0i != s1i { pc = 51; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s1a = Some(rt.intern("\\\\"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 143; continue 'run;
}
51 => {
s0i = l5i;
s1i = 34i32;
if s0i == s1i { pc = 65; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0i = l5i;
s1i = 39i32;
if s0i != s1i { pc = 107; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = l3i;
if s0i != 0 { pc = 84; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0i = l5i;
s1i = 34i32;
if s0i != s1i { pc = 81; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = 39i32;
pc = 83; continue 'run;
}
81 => {
s0i = 34i32;
pc = 83; continue 'run;
}
83 => {
l3i = s0i;
pc = 84; continue 'run;
}
84 => {
s0i = l3i;
s1i = l5i;
if s0i != s1i { pc = 97; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 97; continue 'run;
}
97 => {
s0a = l1a.clone();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 143; continue 'run;
}
107 => {
s0i = l5i;
s0a = rt.init("net/minecraft/nbt/SnbtGrammar").and_then(|()| rt.enter(crate::m11_library_server::c314::m2, &[Value::I(s0i)]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 136; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l1a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 143; continue 'run;
}
136 => {
s0a = l1a.clone();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 143; continue 'run;
}
143 => {
l4i = l4i.wrapping_add(1i32);
pc = 17; continue 'run;
}
149 => {
s0i = l3i;
if s0i != 0 { pc = 156; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0i = 34i32;
l3i = s0i;
pc = 156; continue 'run;
}
156 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l3i;
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setCharAt", "(IC)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l1a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(crate::m11_library_server::c326::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 108; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
pc = match s0i { 34i32 => 52, 39i32 => 52, 92i32 => 52, _ => 68 }; continue 'run;
}
52 => {
s0a = l1a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 102; continue 'run;
}
68 => {
s0i = l3i;
s0a = rt.init("net/minecraft/nbt/SnbtGrammar").and_then(|()| rt.enter(crate::m11_library_server::c314::m2, &[Value::I(s0i)]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 96; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l1a.clone();
s1i = 92i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l1a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 102; continue 'run;
}
96 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 102; continue 'run;
}
102 => {
l2i = l2i.wrapping_add(1i32);
pc = 2; continue 'run;
}
108 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/StringTag", "value", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visit", "(Ljava/lang/String;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["value"], &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["value"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTag", "value", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "copy", "()Lnet/minecraft/nbt/StringTag;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/StringTag$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c325::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/nbt/StringTag", "TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/StringTag")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern(""));
rt.enter(crate::m11_library_server::c326::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/StringTag", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/StringTag",
    super_name: "java/lang/Record",
    interfaces: &["net/minecraft/nbt/PrimitiveTag"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[("forRemoval", AnnotationValue::Bool(true))] }] }, default: None },
        MethodInfo { name: "skipString", descriptor: "(Ljava/io/DataInput;)V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/nbt/StringTag;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Ljava/io/DataOutput;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sizeInBytes", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getId", descriptor: "()B", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Lnet/minecraft/nbt/TagType;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/StringTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/StringTag;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asString", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/TagVisitor;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quoteAndEscape", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quoteAndEscape", descriptor: "(Ljava/lang/String;Ljava/lang/StringBuilder;)V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escapeWithoutQuotes", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escapeWithoutQuotes", descriptor: "(Ljava/lang/String;Ljava/lang/StringBuilder;)V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "SELF_SIZE_IN_BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(36)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TYPE", descriptor: "Lnet/minecraft/nbt/TagType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/StringTag;>;"), annotations: &[] } }, FieldInfo { name: "EMPTY", descriptor: "Lnet/minecraft/nbt/StringTag;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DOUBLE_QUOTE", descriptor: "C", is_static: true, constant: Some(Constant::Int(34)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SINGLE_QUOTE", descriptor: "C", is_static: true, constant: Some(Constant::Int(39)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ESCAPE", descriptor: "C", is_static: true, constant: Some(Constant::Int(92)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NOT_SET", descriptor: "C", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[("value", "Ljava/lang/String;", None)],
};
