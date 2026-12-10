#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("java/lang/System", "out", "Ljava/io/PrintStream;")?.r();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "java/io/PrintStream", "println", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m3, &[]))?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m4, &[]))?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m5, &[]))?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m6, &[]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1a = Some(rt.intern("name"));
s2a = Some(rt.intern("Alex"));
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putString", "(Ljava/lang/String;Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1a = Some(rt.intern("level"));
s2i = 7i32;
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putInt", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = Some(rt.intern("seen"));
s2j = 1234567890123i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putLong", "(Ljava/lang/String;J)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j)])?;
s0a = l0a.clone();
s1a = Some(rt.intern("op"));
s2i = 1i32;
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putBoolean", "(Ljava/lang/String;Z)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = Some(rt.intern("x"));
s2d = f64::from_bits(0x3ff8000000000000);
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putDouble", "(Ljava/lang/String;D)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::D(s2d)])?;
s0a = l0a.clone();
s1a = Some(rt.intern("ids"));
s2i = 3i32;
s2a = rt.new_array(b'I', s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5i = 1i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5i = 2i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5i = 3i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putIntArray", "(Ljava/lang/String;[I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.new_object("net/minecraft/nbt/ListTag")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c23::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("a"));
s1a = rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c77::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l1a.clone();
s1a = Some(rt.intern("b"));
s1a = rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c77::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = Some(rt.intern("tags"));
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c9::m1, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = Some(rt.intern("speed"));
s2f = f32::from_bits(0x3e800000);
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putFloat", "(Ljava/lang/String;F)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::F(s2f)])?;
s0a = l0a.clone();
s1a = Some(rt.intern("inner"));
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("name"));
s2a = Some(rt.intern("?"));
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getStringOr", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = l0a.clone();
s2a = Some(rt.intern("level"));
s3i = 0i32;
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getIntOr", "(Ljava/lang/String;I)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l0a.clone();
s3a = Some(rt.intern("seen"));
s4j = 0i64;
s2j = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getLongOr", "(Ljava/lang/String;J)J", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::J(s4j)])?.j();
s3a = l0a.clone();
s4a = Some(rt.intern("op"));
s5i = 0i32;
s3i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getBooleanOr", "(Ljava/lang/String;Z)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.i();
s4a = l0a.clone();
s5a = Some(rt.intern("missing"));
s4a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getInt", "(Ljava/lang/String;)Ljava/util/Optional;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l0a.clone();
s6a = Some(rt.intern("inner"));
s5i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "contains", "(Ljava/lang/String;)Z", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.i();
s6a = l0a.clone();
s6i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "size", "()I", &[Value::R(s6a.clone())])?.i();
s0a = rt.concat("nbt \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'J', Value::J(s2j)), (b'Z', Value::I(s3i)), (b'L', Value::R(s4a.clone())), (b'Z', Value::I(s5i)), (b'I', Value::I(s6i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = Some(rt.intern("tags"));
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getListOrEmpty", "(Ljava/lang/String;)Lnet/minecraft/nbt/ListTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s2a = Some(rt.intern("tags"));
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getListOrEmpty", "(Ljava/lang/String;)Lnet/minecraft/nbt/ListTag;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = 1i32;
s3a = Some(rt.intern("?"));
s1a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "getStringOr", "(ILjava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?.r();
s2a = l0a.clone();
s3a = Some(rt.intern("inner"));
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getCompoundOrEmpty", "(Ljava/lang/String;)Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("speed"));
s4f = f32::from_bits(0x0);
s2f = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getFloatOr", "(Ljava/lang/String;F)F", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::F(s4f)])?.f();
s0a = rt.concat("nbt list \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'F', Value::F(s2f))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "copy", "()Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = Some(rt.intern("level"));
s2i = 8i32;
rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "putInt", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l3a.clone();
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "remove", "(Ljava/lang/String;)Lnet/minecraft/nbt/Tag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("level"));
s2i = 0i32;
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getIntOr", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1a = l3a.clone();
s2a = Some(rt.intern("level"));
s3i = 0i32;
s1i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getIntOr", "(Ljava/lang/String;I)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l3a.clone();
s3a = Some(rt.intern("x"));
s2i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "contains", "(Ljava/lang/String;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s3a = l0a.clone();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "copy", "()Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s4a.clone())])?.r();
s3i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4a = l0a.clone();
s5a = l3a.clone();
s4i = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s0a = rt.concat("nbt copy \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'Z', Value::I(s4i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/TreeSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "keySet", "()Ljava/util/Set;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/TreeSet", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("nbt sorted keys \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = 5i32;
s2a = rt.init("net/minecraft/nbt/IntTag").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c20::m1, &[Value::I(s2i)]))?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("nbt snbt \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("conformance"));
s1a = Some(rt.intern(".dat"));
s2i = 0i32;
s2a = match rt.new_ref_array("java/nio/file/attribute/FileAttribute", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "createTempFile", "(Ljava/lang/String;Ljava/lang/String;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "writeCompressed", "(Lnet/minecraft/nbt/CompoundTag;Ljava/nio/file/Path;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l4a.clone();
s1a = match rt.init("net/minecraft/nbt/NbtAccounter").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c29::m4, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "readCompressed", "(Ljava/nio/file/Path;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l5a.clone();
s2a = Some(rt.intern("name"));
s3a = Some(rt.intern("?"));
s1a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getStringOr", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = l5a.clone();
s3a = Some(rt.intern("tags"));
s2a = match rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "getListOrEmpty", "(Ljava/lang/String;)Lnet/minecraft/nbt/ListTag;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "size", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = match rt.concat("nbt file \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l4a.clone();
match rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_object("java/io/ByteArrayOutputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l6a = s0a.take();
s0a = match rt.new_object("java/io/DataOutputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l6a.clone();
match rt.invoke(Call::Special, "java/io/DataOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l7a = s0a.take();
s0a = l7a.clone();
s1i = 51966i32;
match rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s1a = l7a.clone();
match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "write", "(Lnet/minecraft/nbt/CompoundTag;Ljava/io/DataOutput;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l7a.clone();
s1a = Some(rt.intern("after"));
match rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l6a.clone();
s0a = match rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l8a = s0a.take();
s0a = match rt.new_object("java/io/DataInputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/io/ByteArrayInputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4a = l8a.clone();
match rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.invoke(Call::Special, "java/io/DataInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l9a = s0a.take();
s0a = l9a.clone();
s0i = match rt.invoke(Call::Virtual, "java/io/DataInputStream", "readInt", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l10i = s0i;
s0a = l9a.clone();
s0a = match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "read", "(Ljava/io/DataInput;)Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l11a = s0a.take();
s0a = l8a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1i = l10i;
s2a = l11a.clone();
s3a = l0a.clone();
s2i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3a = l9a.clone();
s3a = match rt.invoke(Call::Virtual, "java/io/DataInputStream", "readUTF", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4a = l9a.clone();
s4i = match rt.invoke(Call::Virtual, "java/io/DataInputStream", "available", "()I", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = match rt.concat("nbt stream \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'I', Value::I(s4i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_object("java/io/ByteArrayOutputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l12a = s0a.take();
s0a = l0a.clone();
s1a = l12a.clone();
match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "writeCompressed", "(Lnet/minecraft/nbt/CompoundTag;Ljava/io/OutputStream;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_object("java/io/ByteArrayInputStream") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l12a.clone();
s2a = match rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = match rt.init("net/minecraft/nbt/NbtAccounter").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c29::m4, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "net/minecraft/nbt/NbtIo", "readCompressed", "(Ljava/io/InputStream;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l13a = s0a.take();
s0a = l13a.clone();
s1a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l12a.clone();
s1a = match rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = 0i32;
s1i = match rt.array_load(&s1a, s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 255i32;
s1i = s1i & s2i;
s2a = l12a.clone();
s2a = match rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3i = 1i32;
s2i = match rt.array_load(&s2a, s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3i = 255i32;
s2i = s2i & s3i;
s0a = match rt.concat("nbt compressed stream \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 598; continue 'run;
}
583 => {
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("nbt file failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
pc = 598; continue 'run;
}
598 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 583; continue 'run; } return Err(thrown); }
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
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("calcite:home"));
s0a = rt.invoke(Call::Static, "net/minecraft/resources/Identifier", "parse", "(Ljava/lang/String;)Lnet/minecraft/resources/Identifier;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = rt.new_object("java/util/UUID")?;
s1a = s0a.clone(); 
s2j = 81985529216486895i64;
s3j = -81985529216486896i64;
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l1a = s0a.take();
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 64i32;
s4i = -3i32;
rt.invoke(Call::Special, "net/minecraft/core/BlockPos", "<init>", "(III)V", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
l2a = s0a.take();
s0a = rt.get_static("net/minecraft/resources/Identifier", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/resources/Identifier", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s3a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("codec id \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/core/UUIDUtil", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s3a = l3a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/UUID")?;
s2a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/UUID", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = rt.get_static("net/minecraft/core/UUIDUtil", "STRING_CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s3a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s4a = l1a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("codec uuid \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i)), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("net/minecraft/core/BlockPos", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/core/BlockPos", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s3a = l4a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("codec pos \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("conf/GameConformance$Home")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("base"));
s3a = l2a.clone();
s4i = 3i32;
s5a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
rt.enter(crate::m4_conformance::c33::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone())])?;
l5a = s0a.take();
s0a = rt.get_static("conf/GameConformance$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l6a = s0a.take();
s0a = rt.get_static("conf/GameConformance$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonElement")?;
l7a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("codec record nbt \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l7a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("codec record json \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("conf/GameConformance$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "conf/GameConformance$Home")?;
l8a = s0a.take();
s0a = l8a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "conf/GameConformance$Home", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = rt.get_static("conf/GameConformance$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s3a = l7a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "conf/GameConformance$Home")?;
s2a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "conf/GameConformance$Home", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.concat("codec record back \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 2i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 3i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/mojang/serialization/Codec", "STRING", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "listOf", "()Lcom/mojang/serialization/Codec;", &[Value::R(s1a.clone())])?.r();
s2a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s3a = Some(rt.intern("x"));
s4a = Some(rt.intern("y"));
s3a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encodeStart", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "getOrThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("codec list \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("com/mojang/serialization/Codec", "INT", "Lcom/mojang/serialization/codecs/PrimitiveCodec;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = Some(rt.intern("no"));
s2a = rt.init("net/minecraft/nbt/StringTag").and_then(|()| rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c77::m2, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/codecs/PrimitiveCodec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "error", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = rt.get_static("conf/GameConformance$Home", "CODEC", "Lcom/mojang/serialization/Codec;")?.r();
s2a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s3a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s4a = s3a.clone(); 
rt.enter(::calcite_conformance_m15_library_server::m15_library_server::c9::m1, &[Value::R(s4a.clone())])?;
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "parse", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "error", "()Ljava/util/Optional;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s1a.clone())])?.i();
s0a = rt.concat("codec error \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
s1a = rt.get_static("net/minecraft/nbt/NbtOps", "INSTANCE", "Lnet/minecraft/nbt/NbtOps;")?.r();
s2a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JsonOps", "convertTo", "(Lcom/mojang/serialization/DynamicOps;Lcom/google/gson/JsonElement;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/Tag")?;
l9a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("codec convert \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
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
let mut s0d: f64 = 0f64;
let mut s10d: f64 = 0f64;
let mut s11d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9d: f64 = 0f64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x3ff0000000000000);
s3d = f64::from_bits(0x4000000000000000);
s4d = f64::from_bits(0x4008000000000000);
rt.invoke(Call::Special, "net/minecraft/world/phys/Vec3", "<init>", "(DDD)V", &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
l0a = s0a.take();
s0a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0xc000000000000000);
s3d = f64::from_bits(0x3fe0000000000000);
s4d = f64::from_bits(0x4010000000000000);
rt.invoke(Call::Special, "net/minecraft/world/phys/Vec3", "<init>", "(DDD)V", &[Value::R(s1a.clone()), Value::D(s2d), Value::D(s3d), Value::D(s4d)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "add", "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "subtract", "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s4d = f64::from_bits(0x4000000000000000);
s3a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "scale", "(D)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s3a.clone()), Value::D(s4d)])?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "reverse", "()Lnet/minecraft/world/phys/Vec3;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("vec \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = l1a.clone();
s0d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "dot", "(Lnet/minecraft/world/phys/Vec3;)D", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.d();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "cross", "(Lnet/minecraft/world/phys/Vec3;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "length", "()D", &[Value::R(s2a.clone())])?.d();
s3a = l0a.clone();
s3d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "lengthSqr", "()D", &[Value::R(s3a.clone())])?.d();
s4a = l0a.clone();
s5a = l1a.clone();
s4d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "distanceTo", "(Lnet/minecraft/world/phys/Vec3;)D", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.d();
s5a = l0a.clone();
s6a = l1a.clone();
s5d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "distanceToSqr", "(Lnet/minecraft/world/phys/Vec3;)D", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.d();
s0a = rt.concat("vec math \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'D', Value::D(s0d)), (b'L', Value::R(s1a.clone())), (b'D', Value::D(s2d)), (b'D', Value::D(s3d)), (b'D', Value::D(s4d)), (b'D', Value::D(s5d))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "normalize", "()Lnet/minecraft/world/phys/Vec3;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "horizontalDistance", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l0a.clone();
s3d = f64::from_bits(0x4000000000000000);
s4d = f64::from_bits(0x4008000000000000);
s5d = f64::from_bits(0x4010000000000000);
s2a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "multiply", "(DDD)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s2a.clone()), Value::D(s3d), Value::D(s4d), Value::D(s5d)])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s4d = f64::from_bits(0x3ff0000000000000);
s5d = f64::from_bits(0x3ff0000000000000);
s6d = f64::from_bits(0x3ff0000000000000);
s3a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "add", "(DDD)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s3a.clone()), Value::D(s4d), Value::D(s5d), Value::D(s6d)])?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4d = rt.get_field("net/minecraft/world/phys/Vec3", "x", "D", &s4a)?.d();
s5a = l0a.clone();
s5d = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "y", "()D", &[Value::R(s5a.clone())])?.d();
s6a = l0a.clone();
s7a = rt.new_object("net/minecraft/world/phys/Vec3")?;
s8a = s7a.clone(); 
s9d = f64::from_bits(0x3ff0000000000000);
s10d = f64::from_bits(0x4000000000000000);
s11d = f64::from_bits(0x4008000000000000);
rt.invoke(Call::Special, "net/minecraft/world/phys/Vec3", "<init>", "(DDD)V", &[Value::R(s8a.clone()), Value::D(s9d), Value::D(s10d), Value::D(s11d)])?;
s6i = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?.i();
s0a = rt.concat("vec norm \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'D', Value::D(s1d)), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'D', Value::D(s4d)), (b'D', Value::D(s5d)), (b'Z', Value::I(s6i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("net/minecraft/core/BlockPos")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 2i32;
s4i = 3i32;
rt.invoke(Call::Special, "net/minecraft/core/BlockPos", "<init>", "(III)V", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
s0a = rt.invoke(Call::Static, "net/minecraft/world/phys/Vec3", "atCenterOf", "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.new_object("net/minecraft/core/BlockPos")?;
s2a = s1a.clone(); 
s3i = 1i32;
s4i = 2i32;
s5i = 3i32;
rt.invoke(Call::Special, "net/minecraft/core/BlockPos", "<init>", "(III)V", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i)])?;
s1a = rt.invoke(Call::Static, "net/minecraft/world/phys/Vec3", "atBottomCenterOf", "(Lnet/minecraft/core/Vec3i;)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s3d = f64::from_bits(0x3fe6666666666666);
s4d = f64::from_bits(0xbfc999999999999a);
s5d = f64::from_bits(0x0);
s2a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "add", "(DDD)Lnet/minecraft/world/phys/Vec3;", &[Value::R(s2a.clone()), Value::D(s3d), Value::D(s4d), Value::D(s5d)])?.r();
s2a = rt.invoke(Call::Static, "net/minecraft/core/BlockPos", "containing", "(Lnet/minecraft/core/Position;)Lnet/minecraft/core/BlockPos;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("vec block \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("net/minecraft/world/phys/Vec3", "ZERO", "Lnet/minecraft/world/phys/Vec3;")?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("net/minecraft/world/phys/Vec3", "ZERO", "Lnet/minecraft/world/phys/Vec3;")?.r();
s1a = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "normalize", "()Lnet/minecraft/world/phys/Vec3;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s3a = l1a.clone();
s4d = f64::from_bits(0x4010000000000000);
s2i = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "closerThan", "(Lnet/minecraft/core/Position;D)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::D(s4d)])?.i();
s3a = l0a.clone();
s4a = l1a.clone();
s5d = f64::from_bits(0x4018000000000000);
s3i = rt.invoke(Call::Virtual, "net/minecraft/world/phys/Vec3", "closerThan", "(Lnet/minecraft/core/Position;D)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::D(s5d)])?.i();
s0a = rt.concat("vec zero \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5d: f64 = 0f64;
let mut s5f: f32 = 0f32;
let mut s6i: i32 = 0i32;
let mut s7d: f64 = 0f64;
let mut s8i: i32 = 0i32;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = f64::from_bits(0xbff8000000000000);
s0i = rt.invoke(Call::Static, "net/minecraft/util/Mth", "floor", "(D)I", &[Value::D(s0d)])?.i();
s1d = f64::from_bits(0x3ff3333333333333);
s1i = rt.invoke(Call::Static, "net/minecraft/util/Mth", "ceil", "(D)I", &[Value::D(s1d)])?.i();
s2i = 15i32;
s3i = 0i32;
s4i = 10i32;
s2i = rt.invoke(Call::Static, "net/minecraft/util/Mth", "clamp", "(III)I", &[Value::I(s2i), Value::I(s3i), Value::I(s4i)])?.i();
s3d = f64::from_bits(0x3fd0000000000000);
s4d = f64::from_bits(0x0);
s5d = f64::from_bits(0x4020000000000000);
s3d = rt.invoke(Call::Static, "net/minecraft/util/Mth", "lerp", "(DDD)D", &[Value::D(s3d), Value::D(s4d), Value::D(s5d)])?.d();
s4f = f32::from_bits(0x43b90000);
s4f = rt.invoke(Call::Static, "net/minecraft/util/Mth", "wrapDegrees", "(F)F", &[Value::F(s4f)])?.f();
s5f = f32::from_bits(0x41800000);
s5f = rt.invoke(Call::Static, "net/minecraft/util/Mth", "sqrt", "(F)F", &[Value::F(s5f)])?.f();
s6i = -3i32;
s6i = rt.invoke(Call::Static, "net/minecraft/util/Mth", "abs", "(I)I", &[Value::I(s6i)])?.i();
s7d = f64::from_bits(0x3ff8000000000000);
s7d = rt.invoke(Call::Static, "net/minecraft/util/Mth", "square", "(D)D", &[Value::D(s7d)])?.d();
s8i = -7i32;
s9i = 3i32;
s8i = rt.invoke(Call::Static, "net/minecraft/util/Mth", "positiveModulo", "(II)I", &[Value::I(s8i), Value::I(s9i)])?.i();
s0a = rt.concat("mth \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'D', Value::D(s3d)), (b'F', Value::F(s4f)), (b'F', Value::F(s5f)), (b'I', Value::I(s6i)), (b'D', Value::D(s7d)), (b'I', Value::I(s8i))])?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m1, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/GameConformance",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "out", descriptor: "(Ljava/lang/Object;)V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nbt", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "codecs", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "vectors", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maths", descriptor: "()V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
