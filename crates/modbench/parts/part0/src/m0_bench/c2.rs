#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 17i64;
l1j = s0j;
s0i = 0i32;
l3i = s0i;
pc = 6; continue 'run;
}
6 => {
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 37; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0j = l1j;
s1j = 31i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l3i;
s2i = l3i;
s3i = 3i32;
s2i = ((s2i as u32).wrapping_shr(s3i as u32)) as i32;
s1i = s1i ^ s2i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
s0j = l1j;
s1j = l1j;
s2i = 17i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
l1j = s0j;
l3i = l3i.wrapping_add(1i32);
pc = 6; continue 'run;
}
37 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 0i64;
l1j = s0j;
s0i = 0i32;
l3i = s0i;
pc = 4; continue 'run;
}
4 => {
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 167; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 30; continue 'run;
}
30 => {
s0i = l6i;
s1i = 100i32;
if s0i >= s1i { pc = 89; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l4a.clone();
s1a = rt.new_object("java/util/UUID")?;
s2a = s1a.clone(); 
s3i = l3i;
s3j = s3i as i64;
s4i = l6i;
s4j = s4i as i64;
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s2a.clone()), Value::J(s3j), Value::J(s4j)])?;
s2i = l6i;
s3i = 3i32;
s2i = s2i.wrapping_mul(s3i);
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
s1i = l6i;
s2i = 7i32;
s1i = s1i.wrapping_mul(s2i);
s2i = 13i32;
s1i = rt.irem(s1i, s2i)?;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l6i = l6i.wrapping_add(1i32);
pc = 30; continue 'run;
}
89 => {
s0a = l5a.clone();
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 108; continue 'run;
}
108 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 142; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0j = l1j;
s1i = l7i;
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
pc = 108; continue 'run;
}
142 => {
s0j = l1j;
s1a = l5a.clone();
s2i = 50i32;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
l3i = l3i.wrapping_add(1i32);
pc = 4; continue 'run;
}
167 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 0i64;
l1j = s0j;
s0i = 0i32;
l3i = s0i;
pc = 4; continue 'run;
}
4 => {
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 109; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 21; continue 'run;
}
21 => {
s0i = l5i;
s1i = 20i32;
if s0i >= s1i { pc = 67; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l4a.clone();
s1a = Some(rt.intern("player"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 58i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = l5i;
s1d = s1i as f64;
s2d = f64::from_bits(0x3ff8000000000000);
s1d = s1d * s2d;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s1i = 59i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5i = l5i.wrapping_add(1i32);
pc = 21; continue 'run;
}
67 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0j = l1j;
s1a = l5a.clone();
s2a = Some(rt.intern(";"));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1i = rt.array_length(&s1a)?;
s2a = l5a.clone();
s3a = Some(rt.intern("player19"));
s2i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;)I", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
l3i = l3i.wrapping_add(1i32);
pc = 4; continue 'run;
}
109 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/GsonBuilder")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m1_library_gson::c14::m0"), &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "create", "()Lcom/google/gson/Gson;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0j = 0i64;
l2j = s0j;
s0i = 0i32;
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l4i;
s1i = l0i;
if s0i >= s1i { pc = 74; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1a = rt.new_object("bench/Bench$PlayerData")?;
s2a = s1a.clone(); 
rt.enter(crate::m0_bench::c1::m0, &[Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s2a = Some(Obj::class("bench/Bench$PlayerData"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "bench/Bench$PlayerData")?;
l6a = s0a.take();
s0j = l2j;
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l6a.clone();
s2a = rt.get_field("bench/Bench$PlayerData", "homes", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l2j = s0j;
l4i = l4i.wrapping_add(1i32);
pc = 16; continue 'run;
}
74 => {
s0j = l2j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
let mut s8i: i32 = 0i32;
let mut s9i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 0i64;
l1j = s0j;
s0i = 0i32;
l3i = s0i;
pc = 4; continue 'run;
}
4 => {
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 204; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m11_library_server::c258::m1"), &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/ListTag")?;
s1a = s0a.clone(); 
rt.enter(calcite_modkit::linked!("m11_library_server::c272::m0"), &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 30; continue 'run;
}
30 => {
s0i = l6i;
s1i = 10i32;
if s0i >= s1i { pc = 102; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = rt.get_static("bench/Bench$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = rt.new_object("bench/Bench$Home")?;
s3a = s2a.clone(); 
s4i = l6i;
s4a = rt.concat("home\u{1}", &[], &[(b'I', Value::I(s4i))])?;
s5a = rt.new_object("net/minecraft/core/BlockPos")?;
s6a = s5a.clone(); 
s7i = l6i;
s8i = 64i32;
s9i = l6i;
s9i = s9i.wrapping_neg();
rt.enter(calcite_modkit::linked!("m11_library_server::c18::m0"), &[Value::R(s6a.clone()), Value::I(s7i), Value::I(s8i), Value::I(s9i)])?;
s6i = l6i;
rt.enter(crate::m0_bench::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i)])?;
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l7a = s0a.take();
s0a = l5a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l6i = l6i.wrapping_add(1i32);
pc = 30; continue 'run;
}
102 => {
s0a = l4a.clone();
s1a = Some(rt.intern("homes"));
s2a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
s1a = Some(rt.intern("owner"));
s2a = Some(rt.intern("Alex"));
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putString", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l4a.clone();
s1a = Some(rt.intern("homes"));
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getListOrEmpty", "(Ljava/lang/String;)Lnet/minecraft/nbt/ListTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 133; continue 'run;
}
133 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 186; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l7a = s0a.take();
s0j = l1j;
s1a = rt.get_static("bench/Bench$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s3a = l7a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "bench/Bench$Home")?;
s1i = rt.invoke(Call::Virtual, "bench/Bench$Home", "uses", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
pc = 133; continue 'run;
}
186 => {
s0j = l1j;
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
l1j = s0j;
l3i = l3i.wrapping_add(1i32);
pc = 4; continue 'run;
}
204 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3j: i64 = 0i64;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = 1i32;
s2i = l1i;
s3i = 10i32;
s2i = rt.idiv(s2i, s3i)?;
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s0j = rt.invoke(Call::Interface, "java/util/function/IntToLongFunction", "applyAsLong", "(I)J", &[Value::R(s0a.clone()), Value::I(s1i)])?.j();
s0j = rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[])?.j();
l3j = s0j;
s0j = rt.get_static("bench/Bench", "sink", "J")?.j();
s1a = l2a.clone();
s2i = l1i;
s1j = rt.invoke(Call::Interface, "java/util/function/IntToLongFunction", "applyAsLong", "(I)J", &[Value::R(s1a.clone()), Value::I(s2i)])?.j();
s0j = s0j.wrapping_add(s1j);
rt.put_static("bench/Bench", "sink", Value::J(s0j))?;
s0j = rt.invoke(Call::Static, "java/lang/System", "nanoTime", "()J", &[])?.j();
s1j = l3j;
s0j = s0j.wrapping_sub(s1j);
s1j = 1000i64;
s0j = rt.ldiv(s0j, s1j)?;
l5j = s0j;
s0a = rt.get_static("java/lang/System", "out", "Ljava/io/PrintStream;")?.r();
s1a = l0a.clone();
s2i = l1i;
s3j = l5j;
s4j = 1000i64;
s3j = rt.ldiv(s3j, s4j)?;
s1a = rt.concat("bench \u{1} \u{1} rounds: \u{1} ms", &[], &[(b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'J', Value::J(s3j))])?;
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("arithmetic"));
s1i = 5000000i32;
s2a = rt.make_lambda("java/util/function/IntToLongFunction", "applyAsLong", "(I)J", Target::Mod { code: crate::m0_bench::c2::m1, descriptor: "(I)J", is_static: true }, vec![]);
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = Some(rt.intern("collections"));
s1i = 2000i32;
s2a = rt.make_lambda("java/util/function/IntToLongFunction", "applyAsLong", "(I)J", Target::Mod { code: crate::m0_bench::c2::m2, descriptor: "(I)J", is_static: true }, vec![]);
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = Some(rt.intern("strings"));
s1i = 5000i32;
s2a = rt.make_lambda("java/util/function/IntToLongFunction", "applyAsLong", "(I)J", Target::Mod { code: crate::m0_bench::c2::m3, descriptor: "(I)J", is_static: true }, vec![]);
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = Some(rt.intern("gson"));
s1i = 2000i32;
s2a = rt.make_lambda("java/util/function/IntToLongFunction", "applyAsLong", "(I)J", Target::Mod { code: crate::m0_bench::c2::m4, descriptor: "(I)J", is_static: true }, vec![]);
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = Some(rt.intern("nbt-codecs"));
s1i = 500i32;
s2a = rt.make_lambda("java/util/function/IntToLongFunction", "applyAsLong", "(I)J", Target::Mod { code: crate::m0_bench::c2::m5, descriptor: "(I)J", is_static: true }, vec![]);
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]))?;
s0a = rt.get_static("java/lang/System", "out", "Ljava/io/PrintStream;")?.r();
s1j = rt.get_static("bench/Bench", "sink", "J")?.j();
s2j = 0i64;
s1i = s1j.cmp(&s2j) as i32;
if s1i == 0 { pc = 84; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s1i = 1i32;
pc = 85; continue 'run;
}
84 => {
s1i = 0i32;
pc = 85; continue 'run;
}
85 => {
s1a = rt.concat("bench done \u{1}", &[], &[(b'Z', Value::I(s1i))])?;
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m7, &[]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
rt.init("bench/Bench").and_then(|()| rt.enter(crate::m0_bench::c2::m7, &[]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "bench/Bench",
    super_name: "java/lang/Object",
    interfaces: &["net/fabricmc/api/ModInitializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arithmetic", descriptor: "(I)J", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "collections", descriptor: "(I)J", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "strings", descriptor: "(I)J", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gson", descriptor: "(I)J", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nbt", descriptor: "(I)J", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "time", descriptor: "(Ljava/lang/String;ILjava/util/function/IntToLongFunction;)V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onInitialize", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "main", descriptor: "([Ljava/lang/String;)V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "sink", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x8, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
