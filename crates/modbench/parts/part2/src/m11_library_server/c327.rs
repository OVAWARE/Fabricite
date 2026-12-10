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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/StringTagVisitor", "builder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTag", "value", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(crate::m11_library_server::c326::m11, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteTag", "value", "()B", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 98i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ShortTag", "value", "()S", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 115i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntTag", "value", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1j = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongTag", "value", "()J", &[Value::R(s1a.clone())])?.j();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1i = 76i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1f = rt.invoke(Call::Virtual, "net/minecraft/nbt/FloatTag", "value", "()F", &[Value::R(s1a.clone())])?.f();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(F)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1i = 102i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/nbt/DoubleTag", "value", "()D", &[Value::R(s1a.clone())])?.d();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s1i = 100i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = Some(rt.intern("[B;"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ByteArrayTag", "getAsByteArray", "()[B", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l3i;
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 59; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
if s0i == 0 { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l2a.clone();
s2i = l3i;
s1i = rt.array_load(&s1a, s2i)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 66i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 17; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = Some(rt.intern("[I;"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/IntArrayTag", "getAsIntArray", "()[I", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l3i;
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 54; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
if s0i == 0 { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l2a.clone();
s2i = l3i;
s1i = rt.array_load(&s1a, s2i)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 17; continue 'run;
}
54 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = Some(rt.intern("[L;"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "getAsLongArray", "()[J", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l3i;
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 59; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
if s0i == 0 { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l2a.clone();
s2i = l3i;
s1j = rt.array_load(&s1a, s2i)?.j();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1i = 76i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 17; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 91i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 0i32;
l2i = s0i;
pc = 12; continue 'run;
}
12 => {
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 51; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
if s0i == 0 { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 34; continue 'run;
}
34 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "get", "(I)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "accept", "(Lnet/minecraft/nbt/TagVisitor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l2i = l2i.wrapping_add(1i32);
pc = 12; continue 'run;
}
51 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 93i32;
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
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 123i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "entrySet", "()Ljava/util/Set;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.invoke(Call::Static, "java/util/Map$Entry", "comparingByKey", "()Ljava/util/Comparator;", &[])?.r();
rt.invoke(Call::Interface, "java/util/List", "sort", "(Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 0i32;
l3i = s0i;
pc = 33; continue 'run;
}
33 => {
s0i = l3i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 115; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 69; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "handleKeyEscape", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 58i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
s1a = l0a.clone();
rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "accept", "(Lnet/minecraft/nbt/TagVisitor;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 33; continue 'run;
}
115 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1i = 125i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = Some(rt.intern("true"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equalsIgnoreCase", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1a = Some(rt.intern("false"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equalsIgnoreCase", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 43; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.get_static("net/minecraft/nbt/StringTagVisitor", "UNQUOTED_KEY_MATCH", "Ljava/util/regex/Pattern;")?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "matches", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 51; continue 'run;
}
43 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s1a)?.r();
rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(crate::m11_library_server::c326::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 51; continue 'run;
}
51 => {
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
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/StringTagVisitor", "builder", "Ljava/lang/StringBuilder;", &s0a)?.r();
s1a = Some(rt.intern("END"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("[A-Za-z._]+[A-Za-z0-9._+-]*"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/nbt/StringTagVisitor", "UNQUOTED_KEY_MATCH", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/StringTagVisitor",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/TagVisitor"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitString", descriptor: "(Lnet/minecraft/nbt/StringTag;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitByte", descriptor: "(Lnet/minecraft/nbt/ByteTag;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitShort", descriptor: "(Lnet/minecraft/nbt/ShortTag;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitInt", descriptor: "(Lnet/minecraft/nbt/IntTag;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitLong", descriptor: "(Lnet/minecraft/nbt/LongTag;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitFloat", descriptor: "(Lnet/minecraft/nbt/FloatTag;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitDouble", descriptor: "(Lnet/minecraft/nbt/DoubleTag;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitByteArray", descriptor: "(Lnet/minecraft/nbt/ByteArrayTag;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitIntArray", descriptor: "(Lnet/minecraft/nbt/IntArrayTag;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitLongArray", descriptor: "(Lnet/minecraft/nbt/LongArrayTag;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitList", descriptor: "(Lnet/minecraft/nbt/ListTag;)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitCompound", descriptor: "(Lnet/minecraft/nbt/CompoundTag;)V", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "handleKeyEscape", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitEnd", descriptor: "(Lnet/minecraft/nbt/EndTag;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNQUOTED_KEY_MATCH", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "builder", descriptor: "Ljava/lang/StringBuilder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
