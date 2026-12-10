#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/EmptyImmutableListMultimap", "INSTANCE", "Lcom/google/common/collect/EmptyImmutableListMultimap;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableListMultimap$Builder")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c560::m0, &[Value::R(s1a.clone())])?;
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
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.init("com/google/common/collect/ImmutableListMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m2, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMap$Builder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m1, &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 37; continue 'run;
}
37 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 120; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableList$Builder")?;
l7a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 92; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "build", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
pc = 98; continue 'run;
}
92 => {
s0a = l7a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "buildSorted", "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 98; continue 'run;
}
98 => {
l8a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s2a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = l3i;
s1a = l8a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
pc = 37; continue 'run;
}
120 => {
s0a = rt.new_object("com/google/common/collect/ImmutableListMultimap")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "buildOrThrow", "()Lcom/google/common/collect/ImmutableMap;", &[Value::R(s2a.clone())])?.r();
s3i = l3i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m14, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c590::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableListMultimap", "map", "Lcom/google/common/collect/ImmutableMap;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableList")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 22; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
pc = 23; continue 'run;
}
22 => {
s0a = l2a.clone();
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableListMultimap", "inverse", "Lcom/google/common/collect/ImmutableListMultimap;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m17, &[Value::R(s1a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/ImmutableListMultimap", "inverse", &s1a, Value::R(s2a.clone()))?;
pc = 22; continue 'run;
}
21 => {
s0a = l1a.clone();
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/ImmutableListMultimap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m8, &[]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "entries", "()Lcom/google/common/collect/ImmutableCollection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 12; continue 'run;
}
51 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap$Builder", "build", "()Lcom/google/common/collect/ImmutableListMultimap;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
rt.put_field("com/google/common/collect/ImmutableListMultimap", "inverse", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "defaultWriteObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.init("com/google/common/collect/Serialization").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c952::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "defaultReadObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
if s0i >= 0 { pc = 40; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid key count "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m15, &[]))?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 50; continue 'run;
}
50 => {
s0i = l5i;
s1i = l2i;
if s0i >= s1i { pc = 163; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readObject", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0i = l7i;
if s0i > 0 { pc = 104; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid value count "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l7i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
104 => {
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m48, &[]))?.r();
l8a = s0a.take();
s0i = 0i32;
l9i = s0i;
pc = 112; continue 'run;
}
112 => {
s0i = l9i;
s1i = l7i;
if s0i >= s1i { pc = 138; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l8a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readObject", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l9i = l9i.wrapping_add(1i32);
pc = 112; continue 'run;
}
138 => {
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l8a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "build", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = l4i;
s1i = l7i;
s0i = s0i.wrapping_add(s1i);
l4i = s0i;
l5i = l5i.wrapping_add(1i32);
pc = 50; continue 'run;
}
163 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableMap$Builder", "buildOrThrow", "()Lcom/google/common/collect/ImmutableMap;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
pc = 195; continue 'run;
}
172 => {
l6a = s0a.take();
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/IllegalArgumentException", "getMessage", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/InvalidObjectException", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/io/InvalidObjectException")?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
195 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/ImmutableListMultimap")?;
s2a = s1a.clone(); 
s3a = l5a.clone();
s4i = l4i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c561::m14, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
rt.put_field("com/google/common/collect/ImmutableListMultimap", "deserializationReplacement", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 172; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableListMultimap", "deserializationReplacement", "Lcom/google/common/collect/ImmutableListMultimap;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "inverse", "()Lcom/google/common/collect/ImmutableListMultimap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "get", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "replaceValues", "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "removeAll", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "replaceValues", "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "get", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "removeAll", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "replaceValues", "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "removeAll", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableListMultimap", "get", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableListMultimap",
    super_name: "com/google/common/collect/ImmutableMultimap",
    interfaces: &["com/google/common/collect/ListMultimap"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toImmutableListMultimap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatteningToImmutableListMultimap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+Ljava/util/stream/Stream<+TV;>;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableListMultimap$Builder;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableListMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "builderWithExpectedKeys", descriptor: "(I)Lcom/google/common/collect/ImmutableListMultimap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Lcom/google/common/collect/ImmutableListMultimap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Lcom/google/common/collect/Multimap;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/google/common/collect/Multimap<+TK;+TV;>;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromMapEntries", descriptor: "(Ljava/util/Collection;Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/Map$Entry<+TK;+Ljava/util/Collection<+TV;>;>;>;Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromMapBuilderEntries", descriptor: "(Ljava/util/Collection;Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableListMultimap;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Collection<+Ljava/util/Map$Entry<TK;Lcom/google/common/collect/ImmutableCollection$Builder<TV;>;>;>;Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableListMultimap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableMap;I)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMap<TK;Lcom/google/common/collect/ImmutableList<TV;>;>;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Lcom/google/common/collect/ImmutableList<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/ImmutableListMultimap;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableListMultimap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "invert", descriptor: "()Lcom/google/common/collect/ImmutableListMultimap;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/common/collect/ImmutableListMultimap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Lcom/google/common/collect/ImmutableList<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "writeObject", descriptor: "(Ljava/io/ObjectOutputStream;)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/ImmutableMultimap;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Ljava/util/Collection;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/util/Collection;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Ljava/util/Collection;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Ljava/util/List;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Ljava/util/List;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/util/List;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "deserializationReplacement", descriptor: "Lcom/google/common/collect/ImmutableListMultimap;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableListMultimap<**>;"), annotations: &[] } }, FieldInfo { name: "inverse", descriptor: "Lcom/google/common/collect/ImmutableListMultimap;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/ImmutableListMultimap<TV;TK;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMultimap<TK;TV;>;Lcom/google/common/collect/ListMultimap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
