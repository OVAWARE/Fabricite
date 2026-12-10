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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("net/minecraft/nbt/LongArrayTag", "data", &s0a, Value::R(s1a.clone()))?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 22; continue 'run;
}
22 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 48; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l2a.clone();
s1i = l4i;
s0j = rt.array_load(&s0a, s1i)?.j();
l5j = s0j;
s0a = l1a.clone();
s1j = l5j;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeLong", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
l4i = l4i.wrapping_add(1i32);
pc = 22; continue 'run;
}
48 => {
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 24i32;
s1i = 8i32;
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s2a)?.r();
s2i = rt.array_length(&s2a)?;
s1i = s1i.wrapping_mul(s2i);
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 12i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("net/minecraft/nbt/LongArrayTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/StringTagVisitor")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c78::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "visitLongArray", "(Lnet/minecraft/nbt/LongArrayTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/StringTagVisitor", "build", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'J', s0i)?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s1i = 0i32;
s2a = l1a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s4a)?.r();
s4i = rt.array_length(&s4a)?;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = rt.new_object("net/minecraft/nbt/LongArrayTag")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m15_library_server::c25::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/LongArrayTag"));
if s0i == 0 { pc = 37; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongArrayTag")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([J[J)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "hashCode", "([J)I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Interface, "net/minecraft/nbt/TagVisitor", "visitLongArray", "(Lnet/minecraft/nbt/LongArrayTag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s1i = l1i;
s0j = rt.array_load(&s0a, s1i)?.j();
s0a = rt.init("net/minecraft/nbt/LongTag").and_then(|()| rt.enter(crate::m15_library_server::c28::m1, &[Value::J(s0j)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s1i = l1i;
s2a = l3a.clone();
s2j = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "longValue", "()J", &[Value::R(s2a.clone())])?.j();
rt.array_store(&s0a, s1i, Value::J(s2j))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
26 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/NumericTag"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/NumericTag")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s1a)?.r();
s2i = l1i;
s3a = l3a.clone();
s3j = rt.invoke(Call::Interface, "net/minecraft/nbt/NumericTag", "longValue", "()J", &[Value::R(s3a.clone())])?.j();
s1a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(::calcite_conformance_m13_library_commons_lang3::m13_library_commons_lang3::c8::m12, &[Value::R(s1a.clone()), Value::I(s2i), Value::J(s3j)]))?.r();
rt.put_field("net/minecraft/nbt/LongArrayTag", "data", &s0a, Value::R(s1a.clone()))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
32 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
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
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s1i = l1i;
s0j = rt.array_load(&s0a, s1i)?.j();
l2j = s0j;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s1a)?.r();
s2i = l1i;
s1a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(::calcite_conformance_m13_library_commons_lang3::m13_library_commons_lang3::c8::m210, &[Value::R(s1a.clone()), Value::I(s2i)]))?.r();
rt.put_field("net/minecraft/nbt/LongArrayTag", "data", &s0a, Value::R(s1a.clone()))?;
s0j = l2j;
s0a = rt.init("net/minecraft/nbt/LongTag").and_then(|()| rt.enter(crate::m15_library_server::c28::m1, &[Value::J(s0j)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s1a = rt.new_array(b'J', s1i)?;
rt.put_field("net/minecraft/nbt/LongArrayTag", "data", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.get_field("net/minecraft/nbt/LongArrayTag", "data", "[J", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visit", "([J)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "get", "(I)Lnet/minecraft/nbt/LongTag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "remove", "(I)Lnet/minecraft/nbt/LongTag;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongArrayTag", "copy", "()Lnet/minecraft/nbt/LongArrayTag;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/LongArrayTag$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m15_library_server::c24::m0, &[Value::R(s1a.clone())])?;
rt.put_static("net/minecraft/nbt/LongArrayTag", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/LongArrayTag",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/CollectionTag"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([J)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Ljava/io/DataOutput;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sizeInBytes", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getId", descriptor: "()B", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Lnet/minecraft/nbt/TagType;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/LongArrayTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/LongArrayTag;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/TagVisitor;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsLongArray", descriptor: "()[J", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lnet/minecraft/nbt/LongTag;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setTag", descriptor: "(ILnet/minecraft/nbt/Tag;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addTag", descriptor: "(ILnet/minecraft/nbt/Tag;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Lnet/minecraft/nbt/LongTag;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asLongArray", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<[J>;"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "SELF_SIZE_IN_BYTES", descriptor: "I", is_static: true, constant: Some(Constant::Int(24)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TYPE", descriptor: "Lnet/minecraft/nbt/TagType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lnet/minecraft/nbt/TagType<Lnet/minecraft/nbt/LongArrayTag;>;"), annotations: &[] } }, FieldInfo { name: "data", descriptor: "[J", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
