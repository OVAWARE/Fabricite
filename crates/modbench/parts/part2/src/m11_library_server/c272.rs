#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.enter(crate::m11_library_server::c272::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/util/AbstractList", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("net/minecraft/nbt/ListTag", "list", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 21; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = Some(rt.intern(""));
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "get", "(Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
21 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 21; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = Some(rt.intern(""));
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "contains", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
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
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 10i32;
if s0i == s1i { pc = 8; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
8 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 29; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.init("net/minecraft/nbt/ListTag").and_then(|()| rt.enter(crate::m11_library_server::c272::m3, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/ListTag").and_then(|()| rt.enter(crate::m11_library_server::c272::m5, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern(""));
s3a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/util/Map", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m11_library_server::c258::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "identifyRawElementType", "()B", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s1i = l2i;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 72; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l4a = s0a.take();
s0i = l2i;
s1a = l4a.clone();
s0a = rt.init("net/minecraft/nbt/ListTag").and_then(|()| rt.enter(crate::m11_library_server::c272::m4, &[Value::I(s0i), Value::R(s1a.clone())]))?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "write", "(Ljava/io/DataOutput;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 37; continue 'run;
}
72 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "getId", "()B", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0i = l1i;
if s0i != 0 { pc = 49; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l4i;
l1i = s0i;
pc = 58; continue 'run;
}
49 => {
s0i = l1i;
s1i = l4i;
if s0i == s1i { pc = 58; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0i = 10i32;
return Ok(Value::I(s0i));
}
58 => {
pc = 12; continue 'run;
}
61 => {
s0i = l1i;
return Ok(Value::I(s0i));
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 24; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("net/minecraft/nbt/ListTag").and_then(|()| rt.enter(crate::m11_library_server::c272::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 30; continue 'run;
}
24 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 30; continue 'run;
}
30 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0i = 36i32;
l1i = s0i;
s0i = l1i;
s1i = 4i32;
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0i = l1i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "sizeInBytes", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
pc = 27; continue 'run;
}
58 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 9i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/nbt/ListTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "visitList", "(Lnet/minecraft/nbt/ListTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "build", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getCompound", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Construct { owner: "net/minecraft/nbt/CompoundTag", descriptor: "()V" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/ListTag"));
if s0i == 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ListTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getList", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Construct { owner: "net/minecraft/nbt/ListTag", descriptor: "()V" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseGet", "(Ljava/util/function/Supplier;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ListTag")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getOptional", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "net/minecraft/nbt/Tag", name: "asShort", descriptor: "()Ljava/util/Optional;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "shortValue", "()S", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
28 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getOptional", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "net/minecraft/nbt/Tag", name: "asInt", descriptor: "()Ljava/util/Optional;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
28 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/IntArrayTag"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/IntArrayTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntArrayTag", "getAsIntArray", "()[I", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/LongArrayTag"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongArrayTag")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "getAsLongArray", "()[J", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getOptional", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "net/minecraft/nbt/Tag", name: "asDouble", descriptor: "()Ljava/util/Optional;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2d: f64 = 0f64;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 30; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l4a = s0a.take();
s0a = l4a.clone();
s0d = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
return Ok(Value::D(s0d));
}
30 => {
s0d = l2d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getOptional", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "net/minecraft/nbt/Tag", name: "asFloat", descriptor: "()Ljava/util/Optional;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0f = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "floatValue", "()F", &[Value::R(s0a.clone())])?.f();
return Ok(Value::F(s0f));
}
28 => {
s0f = l2f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getOptional", "(I)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "net/minecraft/nbt/Tag", name: "asString", descriptor: "()Ljava/util/Optional;" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "flatMap", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/StringTag"));
if s0i == 0 { pc = 33; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/StringTag")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
l5a = s0a.take();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
35 => {
l4a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l4a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 35; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i < 0 { pc = 33; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 33; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
pc = 34; continue 'run;
}
33 => {
s0a = None;
pc = 34; continue 'run;
}
34 => {
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getNullable", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s2a = l2a.clone();
rt.invoke(Call::Interface, "java/util/List", "add", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1i = l1i;
s2a = l2a.clone();
rt.invoke(Call::Interface, "java/util/List", "add", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "copy", "()Lnet/minecraft/nbt/Tag;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 27; continue 'run;
}
62 => {
s0a = rt.new_object("net/minecraft/nbt/ListTag")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m11_library_server::c272::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/ListTag"));
if s0i == 0 { pc = 37; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/ListTag")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = 1i32;
pc = 38; continue 'run;
}
37 => {
s0i = 0i32;
pc = 38; continue 'run;
}
38 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/util/AbstractList", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_server::c272::m53, descriptor: "(Lnet/minecraft/nbt/Tag;Ljava/util/function/Consumer;)V", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "mapMulti", "(Ljava/util/function/BiConsumer;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Interface, "net/minecraft/nbt/TagVisitor", "visitList", "(Lnet/minecraft/nbt/ListTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s0a)?.r();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "identifyRawElementType", "()B", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = rt.get_static("net/minecraft/nbt/ListTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", "[I")?.r();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.init("net/minecraft/nbt/TagTypes").and_then(|()| rt.enter(crate::m11_library_server::c335::m1, &[Value::I(s2i)]))?.r();
s3a = l0a.clone();
s3a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s3a)?.r();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitList", "(Lnet/minecraft/nbt/TagType;I)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$ValueResult", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 56, 2i32 => 60, _ => 67 }; continue 'run;
}
56 => {
s0a = rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "HALT", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;")?.r();
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitContainerEnd", "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
67 => {
s0i = 0i32;
l3i = s0i;
pc = 69; continue 'run;
}
69 => {
s0i = l3i;
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 221; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/ListTag", "list", "Ljava/util/List;", &s1a)?.r();
s2i = l3i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.init("net/minecraft/nbt/ListTag").and_then(|()| rt.enter(crate::m11_library_server::c272::m4, &[Value::I(s0i), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = rt.get_static("net/minecraft/nbt/ListTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", "[I")?.r();
s1a = l1a.clone();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "getType", "()Lnet/minecraft/nbt/TagType;", &[Value::R(s2a.clone())])?.r();
s3i = l3i;
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitElement", "(Lnet/minecraft/nbt/TagType;I)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.r();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$EntryResult", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 148, 2i32 => 155, 3i32 => 152, _ => 162 }; continue 'run;
}
148 => {
s0a = rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "HALT", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;")?.r();
return Ok(Value::R(s0a.clone()));
}
152 => {
pc = 215; continue 'run;
}
155 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitContainerEnd", "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
162 => {
s0a = rt.get_static("net/minecraft/nbt/ListTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", "[I")?.r();
s1a = l4a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "accept", "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$ValueResult", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 204, 2i32 => 208, _ => 215 }; continue 'run;
}
204 => {
s0a = rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "HALT", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;")?.r();
return Ok(Value::R(s0a.clone()));
}
208 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitContainerEnd", "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
215 => {
l3i = l3i.wrapping_add(1i32);
pc = 69; continue 'run;
}
221 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitContainerEnd", "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "remove", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(ILnet/minecraft/nbt/Tag;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "net/minecraft/nbt/Tag")?;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "set", "(ILnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "get", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "copy", "()Lnet/minecraft/nbt/ListTag;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/CompoundTag"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/CompoundTag")?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 19; continue 'run;
}
19 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/ListTag$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_server::c270::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/nbt/ListTag", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/ListTag",
    super_name: "java/util/AbstractList",
    interfaces: &["net/minecraft/nbt/CollectionTag"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/List;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/List<Lnet/minecraft/nbt/Tag;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "tryUnwrap", descriptor: "(Lnet/minecraft/nbt/CompoundTag;)Lnet/minecraft/nbt/Tag;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWrapper", descriptor: "(Lnet/minecraft/nbt/CompoundTag;)Z", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapIfNeeded", descriptor: "(BLnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapElement", descriptor: "(Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/CompoundTag;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Ljava/io/DataOutput;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identifyRawElementType", descriptor: "()B", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAndUnwrap", descriptor: "(Lnet/minecraft/nbt/Tag;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sizeInBytes", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getId", descriptor: "()B", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Lnet/minecraft/nbt/TagType;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCompound", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Lnet/minecraft/nbt/CompoundTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getCompoundOrEmpty", descriptor: "(I)Lnet/minecraft/nbt/CompoundTag;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getListOrEmpty", descriptor: "(I)Lnet/minecraft/nbt/ListTag;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getShort", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Ljava/lang/Short;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getShortOr", descriptor: "(IS)S", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getIntOr", descriptor: "(II)I", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getIntArray", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<[I>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLongArray", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<[J>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDouble", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Ljava/lang/Double;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDoubleOr", descriptor: "(ID)D", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getFloatOr", descriptor: "(IF)F", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getString", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Ljava/util/Optional<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getStringOr", descriptor: "(ILjava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNullable", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOptional", descriptor: "(I)Ljava/util/Optional;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(I)Ljava/util/Optional<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILnet/minecraft/nbt/Tag;)V", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTag", descriptor: "(ILnet/minecraft/nbt/Tag;)Z", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addTag", descriptor: "(ILnet/minecraft/nbt/Tag;)Z", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/ListTag;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compoundStream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Lnet/minecraft/nbt/CompoundTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/TagVisitor;)V", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compoundStream$0", descriptor: "(Lnet/minecraft/nbt/Tag;Ljava/util/function/Consumer;)V", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "WRAPPER_MARKER", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SELF_SIZE_IN_BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(36)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TYPE", descriptor: "Lnet/minecraft/nbt/TagType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] } }, FieldInfo { name: "list", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lnet/minecraft/nbt/Tag;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("Ljava/util/AbstractList<Lnet/minecraft/nbt/Tag;>;Lnet/minecraft/nbt/CollectionTag;"), annotations: &[] },
    record: &[],
};
