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
rt.enter(crate::m10_library_joml::c13::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$0", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s1a.is_some() { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s1a = Some(rt.intern("java.nio.Buffer"));
s1a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = s1a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$0", Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 24; continue 'run;
}
21 => {
s1a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$0", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 24; continue 'run;
}
24 => {
s2a = Some(rt.intern("address"));
s1a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m16, &[Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0j = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
return Ok(Value::J(s0j));
}
33 => {
l0a = s0a.take();
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 33; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
5 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/NoClassDefFoundError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/NoClassDefFoundError", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/NoClassDefFoundError", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassNotFoundException") { s0a = Some(thrown.0); pc = 5; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix4f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 16i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 2i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l4i = s0i;
s0i = l3i;
s1i = 3i32;
s0i = s0i & s1i;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix4f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$1", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix4f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix4d"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 16i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 2i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l4i = s0i;
s0i = l3i;
s1i = 3i32;
s0i = s0i & s1i;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix4d"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$2", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 3i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix4d element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix4x3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 12i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 3i32;
s0i = rt.idiv(s0i, s1i)?;
l4i = s0i;
s0i = l3i;
s1i = 3i32;
s0i = rt.irem(s0i, s1i)?;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix4x3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$3", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix4x3f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 9i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 3i32;
s0i = rt.idiv(s0i, s1i)?;
l4i = s0i;
s0i = l3i;
s1i = 3i32;
s0i = rt.irem(s0i, s1i)?;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$4", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix3f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix3d"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 9i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 3i32;
s0i = rt.idiv(s0i, s1i)?;
l4i = s0i;
s0i = l3i;
s1i = 3i32;
s0i = rt.irem(s0i, s1i)?;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix3d"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$5", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 3i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix3d element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix3x2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 6i32;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l3i;
s1i = 2i32;
s0i = rt.idiv(s0i, s1i)?;
l4i = s0i;
s0i = l3i;
s1i = 2i32;
s0i = rt.irem(s0i, s1i)?;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = Some(rt.intern("org.joml.Matrix3x2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
71 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$6", "Ljava/lang/Class;")?.r();
pc = 74; continue 'run;
}
74 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 134; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix3x2f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
134 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
140 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Matrix2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("m00"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 1i32;
l3i = s0i;
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 4i32;
if s0i >= s1i { pc = 139; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = l3i;
s1i = 2i32;
s0i = rt.idiv(s0i, s1i)?;
l4i = s0i;
s0i = l3i;
s1i = 2i32;
s0i = rt.irem(s0i, s1i)?;
l5i = s0i;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 70; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = Some(rt.intern("org.joml.Matrix2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", Value::R(s1a.clone()))?;
pc = 73; continue 'run;
}
70 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$7", "Ljava/lang/Class;")?.r();
pc = 73; continue 'run;
}
73 => {
s1a = rt.new_object("java/lang/StringBuffer")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("m"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(I)Ljava/lang/StringBuffer;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l6j = s0j;
s0j = l6j;
s1j = l1j;
s2i = l3i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 133; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Matrix2f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
133 => {
l3i = l3i.wrapping_add(1i32);
pc = 37; continue 'run;
}
139 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector4f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 3i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("y"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("z"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("w"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l3a = s0a.take();
s0i = 1i32;
l4i = s0i;
pc = 58; continue 'run;
}
58 => {
s0i = l4i;
s1i = 4i32;
if s0i >= s1i { pc = 133; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 82; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = Some(rt.intern("org.joml.Vector4f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", Value::R(s1a.clone()))?;
pc = 85; continue 'run;
}
82 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$8", "Ljava/lang/Class;")?.r();
pc = 85; continue 'run;
}
85 => {
s1a = l3a.clone();
s2i = l4i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l5j = s0j;
s0j = l5j;
s1j = l1j;
s2i = l4i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 127; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector4f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
127 => {
l4i = l4i.wrapping_add(1i32);
pc = 58; continue 'run;
}
133 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector4i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 3i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("y"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("z"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("w"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l3a = s0a.take();
s0i = 1i32;
l4i = s0i;
pc = 58; continue 'run;
}
58 => {
s0i = l4i;
s1i = 4i32;
if s0i >= s1i { pc = 133; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 82; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = Some(rt.intern("org.joml.Vector4i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", Value::R(s1a.clone()))?;
pc = 85; continue 'run;
}
82 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$9", "Ljava/lang/Class;")?.r();
pc = 85; continue 'run;
}
85 => {
s1a = l3a.clone();
s2i = l4i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l5j = s0j;
s0j = l5j;
s1j = l1j;
s2i = l4i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 127; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector4i element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
127 => {
l4i = l4i.wrapping_add(1i32);
pc = 58; continue 'run;
}
133 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("y"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("z"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l3a = s0a.take();
s0i = 1i32;
l4i = s0i;
pc = 53; continue 'run;
}
53 => {
s0i = l4i;
s1i = 3i32;
if s0i >= s1i { pc = 128; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 77; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = Some(rt.intern("org.joml.Vector3f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", Value::R(s1a.clone()))?;
pc = 80; continue 'run;
}
77 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$10", "Ljava/lang/Class;")?.r();
pc = 80; continue 'run;
}
80 => {
s1a = l3a.clone();
s2i = l4i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l5j = s0j;
s0j = l5j;
s1j = l1j;
s2i = l4i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 122; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector3f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
122 => {
l4i = l4i.wrapping_add(1i32);
pc = 53; continue 'run;
}
128 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector3i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("y"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("z"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l3a = s0a.take();
s0i = 1i32;
l4i = s0i;
pc = 53; continue 'run;
}
53 => {
s0i = l4i;
s1i = 3i32;
if s0i >= s1i { pc = 128; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 77; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = Some(rt.intern("org.joml.Vector3i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", Value::R(s1a.clone()))?;
pc = 80; continue 'run;
}
77 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$11", "Ljava/lang/Class;")?.r();
pc = 80; continue 'run;
}
80 => {
s1a = l3a.clone();
s2i = l4i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l5j = s0j;
s0j = l5j;
s1j = l1j;
s2i = l4i;
s3i = 2i32;
s2i = s2i.wrapping_shl(s3i as u32);
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 122; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector3i element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
122 => {
l4i = l4i.wrapping_add(1i32);
pc = 53; continue 'run;
}
128 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 53; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = Some(rt.intern("org.joml.Vector2f"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", Value::R(s1a.clone()))?;
pc = 56; continue 'run;
}
53 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$12", "Ljava/lang/Class;")?.r();
pc = 56; continue 'run;
}
56 => {
s1a = Some(rt.intern("y"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l3j = s0j;
s0j = l3j;
s1j = l1j;
s2j = 4i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 90; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector2f element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
90 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("org.joml.Vector2i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", Value::R(s1a.clone()))?;
pc = 21; continue 'run;
}
18 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", "Ljava/lang/Class;")?.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l1j = s0j;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 53; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = Some(rt.intern("org.joml.Vector2i"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", Value::R(s1a.clone()))?;
pc = 56; continue 'run;
}
53 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$13", "Ljava/lang/Class;")?.r();
pc = 56; continue 'run;
}
56 => {
s1a = Some(rt.intern("y"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "objectFieldOffset", "(Ljava/lang/reflect/Field;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
l3j = s0j;
s0j = l3j;
s1j = l1j;
s2j = 4i64;
s1j = s1j.wrapping_add(s2j);
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 90; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unexpected Vector2i element offset"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
90 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
l2a = s0a.take();
pc = 2; continue 'run;
}
2 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 25; continue 'run;
}
19 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 2; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("java/lang/NoSuchFieldException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuffer")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" does not exist in "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" or any of its superclasses."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NoSuchFieldException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldException") { s0a = Some(thrown.0); pc = 10; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/SecurityException") { s0a = Some(thrown.0); pc = 19; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;")?.r();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("sun.misc.Unsafe"));
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())]))?.r();
s1a = s0a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", Value::R(s1a.clone()))?;
pc = 22; continue 'run;
}
19 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;")?.r();
pc = 22; continue 'run;
}
22 => {
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0i = 0i32;
l1i = s0i;
pc = 28; continue 'run;
}
28 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 120; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;")?.r();
if s1a.is_some() { pc = 61; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s1a = Some(rt.intern("sun.misc.Unsafe"));
s1a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s1a.clone())]))?.r();
s2a = s1a.clone(); 
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", Value::R(s2a.clone()))?;
pc = 64; continue 'run;
}
61 => {
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;")?.r();
pc = 64; continue 'run;
}
64 => {
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 73; continue 'run; }
pc = 70; continue 'run;
}
70 => {
pc = 114; continue 'run;
}
73 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 114; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isFinal", "(I)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 95; continue 'run; }
pc = 92; continue 'run;
}
92 => {
pc = 114; continue 'run;
}
95 => {
s0a = l2a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = None;
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "sun/misc/Unsafe") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
109 => {
l4a = s0a.take();
pc = 120; continue 'run;
}
114 => {
l1i = l1i.wrapping_add(1i32);
pc = 28; continue 'run;
}
120 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 109; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l3i;
s1i = 8i32;
if s0i >= s1i { pc = 42; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3i = l3i;
s4i = 3i32;
s3i = s3i.wrapping_shl(s4i as u32);
s3j = s3i as i64;
s2j = s2j.wrapping_add(s3j);
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s6i = l3i;
s7i = 3i32;
s6i = s6i.wrapping_shl(s7i as u32);
s6j = s6i as i64;
s5j = s5j.wrapping_add(s6j);
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
42 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l4i;
s1i = 4i32;
if s0i >= s1i { pc = 46; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3i = 12i32;
s4i = l4i;
s3i = s3i.wrapping_mul(s4i);
s3j = s3i as i64;
s2j = s2j.wrapping_add(s3j);
s3a = l3a.clone();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s6i = l4i;
s7i = 4i32;
s6i = s6i.wrapping_shl(s7i as u32);
s6j = s6i as i64;
s5j = s5j.wrapping_add(s6j);
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l4i = l4i.wrapping_add(1i32);
pc = 7; continue 'run;
}
46 => {
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 44i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l3i;
s1i = 6i32;
if s0i >= s1i { pc = 42; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3i = l3i;
s4i = 3i32;
s3i = s3i.wrapping_shl(s4i as u32);
s3j = s3i as i64;
s2j = s2j.wrapping_add(s3j);
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s6i = l3i;
s7i = 3i32;
s6i = s6i.wrapping_shl(s7i as u32);
s6j = s6i as i64;
s5j = s5j.wrapping_add(s6j);
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
42 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 12i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 28i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 36i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 40i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 44i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 48i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m03", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 52i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m13", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 56i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m23", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 60i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m33", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m00", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m10", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m20", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 12i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m30", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m01", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m11", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m21", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 28i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m31", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m02", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 36i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m12", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 40i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m22", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l3a.clone();
s1a = None;
s2j = l1j;
s3j = 44i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "m32", "()F", &[Value::R(s3a.clone())])?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s5j: i64 = 0i64;
let mut s6j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Vector4f_x", "J")?.j();
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Vector4f_x", "J")?.j();
s6j = 8i64;
s5j = s5j.wrapping_add(s6j);
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m64(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s5j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Vector3f_x", "J")?.j();
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3f = rt.get_field("org/joml/Vector3f", "z", "F", &s3a)?.f();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s5j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Vector3i_x", "J")?.j();
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3a = l0a.clone();
s3i = rt.get_field("org/joml/Vector3i", "z", "I", &s3a)?.i();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putInt", "(Ljava/lang/Object;JI)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s5j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = None;
s2j = l1j;
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4a = l0a.clone();
s5j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Vector2f_x", "J")?.j();
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::J(s5j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m73(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l3i;
s1i = 8i32;
if s0i >= s1i { pc = 41; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l0a.clone();
s2j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s3i = l3i;
s4i = 3i32;
s3i = s3i.wrapping_shl(s4i as u32);
s3j = s3i as i64;
s2j = s2j.wrapping_add(s3j);
s3a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s4j = l1j;
s5i = l3i;
s6i = 3i32;
s5i = s5i.wrapping_shl(s6i as u32);
s5j = s5i as i64;
s4j = s4j.wrapping_add(s5j);
s3j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(J)J", &[Value::R(s3a.clone()), Value::J(s4j)])?.j();
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
41 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m74(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2j = l1j;
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m00", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m10", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m20", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 12i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m30", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m01", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m11", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m21", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 28i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m31", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m02", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 36i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m12", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 40i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m22", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 44i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m32", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 48i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m03", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 52i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m13", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 56i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m23", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
s1a = l3a.clone();
s2j = l1j;
s3j = 60i64;
s2j = s2j.wrapping_add(s3j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(J)F", &[Value::R(s1a.clone()), Value::J(s2j)])?.f();
s0a = rt.invoke(Call::Virtual, "org/joml/Matrix4f", "_m33", "(F)Lorg/joml/Matrix4f;", &[Value::R(s0a.clone()), Value::F(s1f)])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector4f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 4i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector4f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 8i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector4f", "z", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 12i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector4f", "w", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m101(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector3f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 4i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector3f", "y", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 8i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector3f", "z", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m103(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s1i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getInt", "(Ljava/lang/Object;J)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.i();
rt.put_field("org/joml/Vector3i", "x", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 4i64;
s3j = s3j.wrapping_add(s4j);
s1i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getInt", "(Ljava/lang/Object;J)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.i();
rt.put_field("org/joml/Vector3i", "y", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 8i64;
s3j = s3j.wrapping_add(s4j);
s1i = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getInt", "(Ljava/lang/Object;J)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.i();
rt.put_field("org/joml/Vector3i", "z", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m105(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector2f", "x", &s0a, Value::F(s1f))?;
s0a = l0a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = None;
s3j = l1j;
s4j = 4i64;
s3j = s3j.wrapping_add(s4j);
s1f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.f();
rt.put_field("org/joml/Vector2f", "y", &s0a, Value::F(s1f))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m109(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
let mut s3j: i64 = 0i64;
let mut s4f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l5f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l15a = s0a.take();
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l8f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 12i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l8f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 28i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m110(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4f: f32 = 0f32;
let mut s4j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l5f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l15a = s0a.take();
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l8f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f - s4f;
s3i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s3f)])?.i();
s3j = s3i as i64;
s4j = 4294967295i64;
s3j = s3j & s4j;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l8f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f + s4f;
s3i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s3f)])?.i();
s3j = s3i as i64;
s4j = 4294967295i64;
s3j = s3j & s4j;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 36i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 40i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
s3i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s3f)])?.i();
s3j = s3i as i64;
s4j = 4294967295i64;
s3j = s3j & s4j;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 48i64;
s2j = s2j.wrapping_add(s3j);
s3j = 0i64;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 56i64;
s2j = s2j.wrapping_add(s3j);
s3j = 4575657221408423936i64;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m111(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10f: f32 = 0f32;
let mut l11f: f32 = 0f32;
let mut l12f: f32 = 0f32;
let mut l13f: f32 = 0f32;
let mut l14f: f32 = 0f32;
let mut l15a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3f: f32 = 0f32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8f: f32 = 0f32;
let mut l9f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
let mut s3j: i64 = 0i64;
let mut s4f: f32 = 0f32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "x", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f + s1f;
l3f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "y", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f + s1f;
l4f = s0f;
s0a = l0a.clone();
s0f = rt.get_field("org/joml/Quaternionf", "z", "F", &s0a)?.f();
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f + s1f;
l5f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "x", "F", &s1a)?.f();
s0f = s0f * s1f;
l6f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l7f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l8f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "y", "F", &s1a)?.f();
s0f = s0f * s1f;
l9f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l10f = s0f;
s0f = l3f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l11f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "z", "F", &s1a)?.f();
s0f = s0f * s1f;
l12f = s0f;
s0f = l4f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l13f = s0f;
s0f = l5f;
s1a = l0a.clone();
s1f = rt.get_field("org/joml/Quaternionf", "w", "F", &s1a)?.f();
s0f = s0f * s1f;
l14f = s0f;
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
l15a = s0a.take();
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l8f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 4i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 8i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 12i64;
s2j = s2j.wrapping_add(s3j);
s3f = l9f;
s4f = l14f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 16i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l8f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 20i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 24i64;
s2j = s2j.wrapping_add(s3j);
s3f = l10f;
s4f = l13f;
s3f = s3f + s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 28i64;
s2j = s2j.wrapping_add(s3j);
s3f = l12f;
s4f = l11f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 32i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x3f800000);
s4f = l7f;
s3f = s3f - s4f;
s4f = l6f;
s3f = s3f - s4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 36i64;
s2j = s2j.wrapping_add(s3j);
s3j = 0i64;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putLong", "(Ljava/lang/Object;JJ)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
s0a = l15a.clone();
s1a = None;
s2j = l1j;
s3j = 44i64;
s2j = s2j.wrapping_add(s3j);
s3f = f32::from_bits(0x0);
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m112(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Must use a direct buffer"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m113(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 36i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m109, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m275, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m114(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 9i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m109, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m276, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m115(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 7; continue 'run; }
pc = 4; continue 'run;
}
4 => {
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m112, &[]))?;
pc = 7; continue 'run;
}
7 => {
s0i = l2i;
s1i = l0i;
s0i = s0i.wrapping_sub(s1i);
s1i = l3i;
if s0i >= s1i { pc = 22; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/nio/BufferOverflowException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/nio/BufferOverflowException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m116(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 64i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m110, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m277, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m117(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m110, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m278, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m118(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 48i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m111, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m279, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m119(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m111, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m280, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m120(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m18, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m121(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 64i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m18, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m122(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m19, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m123(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 48i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m19, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m124(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m20, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m125(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 48i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m20, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m142(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m29, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m143(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 64i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m29, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m48, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m144(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m30, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m49, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m145(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 48i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m30, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m50, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m205(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 4i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m61, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m118, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m206(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m61, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m119, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m209(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 3i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m64, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m124, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m210(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m64, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m125, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m215(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 3i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m67, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m130, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m216(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m67, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m131, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m217(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 2i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m69, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m134, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m218(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 8i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m115, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m69, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m135, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m225(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m73, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m143, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 59; continue 'run;
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m226(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 64i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m73, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m144, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m227(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s3i = l2i;
s3j = s3i as i64;
s4i = 4i32;
s3j = s3j.wrapping_shl(s4i as u32);
s2j = s2j.wrapping_add(s3j);
s3i = l3i;
s3j = s3i as i64;
s4i = 2i32;
s3j = s3j.wrapping_shl(s4i as u32);
s2j = s2j.wrapping_add(s3j);
s0f = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getFloat", "(Ljava/lang/Object;J)F", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j)])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m228(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4f = args.get(4).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s1a = l1a.clone();
s2j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", "J")?.j();
s3i = l2i;
s3j = s3i as i64;
s4i = 4i32;
s3j = s3j.wrapping_shl(s4i as u32);
s2j = s2j.wrapping_add(s3j);
s3i = l3i;
s3j = s3i as i64;
s4i = 2i32;
s3j = s3j.wrapping_shl(s4i as u32);
s2j = s2j.wrapping_add(s3j);
s3f = l4f;
rt.invoke(Call::Virtual, "sun/misc/Unsafe", "putFloat", "(Ljava/lang/Object;JF)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::J(s2j), Value::F(s3f)])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m244(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 7; continue 'run; }
pc = 4; continue 'run;
}
4 => {
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m112, &[]))?;
pc = 7; continue 'run;
}
7 => {
s0i = l2i;
s1i = l0i;
s0i = s0i.wrapping_sub(s1i);
s1i = l3i;
if s0i >= s1i { pc = 22; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/nio/BufferUnderflowException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/nio/BufferUnderflowException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m264(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 4i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m98, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m175, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m265(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 16i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m98, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m176, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m268(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 3i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m101, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m181, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m269(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m101, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m182, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m272(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 3i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/IntBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m103, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m185, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m273(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 12i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m103, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m186, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m274(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 2i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/FloatBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s3i = 2i32;
s2j = s2j.wrapping_shl(s3i as u32);
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m105, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 58; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m189, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m275(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "DEBUG", "Z")?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l2i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "isDirect", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "capacity", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 8i32;
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m244, &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/nio/ByteBuffer", "order", "()Ljava/nio/ByteOrder;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/ByteOrder", "nativeOrder", "()Ljava/nio/ByteOrder;", &[])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;")?.r();
s2a = l3a.clone();
s3j = rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", "J")?.j();
s1j = rt.invoke(Call::Virtual, "sun/misc/Unsafe", "getLong", "(Ljava/lang/Object;J)J", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j)])?.j();
s2i = l2i;
s2j = s2i as i64;
s1j = s1j.wrapping_add(s2j);
rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m105, &[Value::R(s0a.clone()), Value::J(s1j)]))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
rt.enter(crate::m10_library_joml::c13::m190, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m280(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m17, &[]))?.r();
rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", Value::R(s0a.clone()))?;
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m1, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "ADDRESS", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m3, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4f_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m4, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4d_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m5, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix4x3f_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m6, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix3f_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m7, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix3d_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m8, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix3x2f_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m9, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Matrix2f_m00", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m10, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector4f_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m11, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector4i_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m12, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector3f_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m13, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector3i_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m14, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector2f_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m15, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "Vector2i_x", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "UNSAFE", "Lsun/misc/Unsafe;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$15", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s1a.is_some() { pc = 112; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s1a = Some(rt.intern("[F"));
s1a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = s1a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$15", Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 115; continue 'run;
}
112 => {
s1a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$15", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 115; continue 'run;
}
115 => {
s0i = match rt.invoke(Call::Virtual, "sun/misc/Unsafe", "arrayBaseOffset", "(Ljava/lang/Class;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0j = s0i as i64;
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "floatArrayOffset", Value::J(s0j)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 141; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = Some(rt.intern("sun.misc.Unsafe"));
s0a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 144; continue 'run;
}
141 => {
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 144; continue 'run;
}
144 => {
s1a = Some(rt.intern("getLong"));
s2i = 2i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s5a.is_some() { pc = 172; continue 'run; }
pc = 159; continue 'run;
}
159 => {
s5a = Some(rt.intern("java.lang.Object"));
s5a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s5a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s6a = s5a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", Value::R(s6a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 175; continue 'run;
}
172 => {
s5a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 175; continue 'run;
}
175 => {
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 1i32;
s5a = match rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 205; continue 'run; }
pc = 192; continue 'run;
}
192 => {
s0a = Some(rt.intern("sun.misc.Unsafe"));
s0a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 208; continue 'run;
}
205 => {
s0a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$14", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 208; continue 'run;
}
208 => {
s1a = Some(rt.intern("putLong"));
s2i = 3i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s5a.is_some() { pc = 236; continue 'run; }
pc = 223; continue 'run;
}
223 => {
s5a = Some(rt.intern("java.lang.Object"));
s5a = match rt.init("org/joml/MemUtil$MemUtilUnsafe").and_then(|()| rt.enter(crate::m10_library_joml::c21::m2, &[Value::R(s5a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s6a = s5a.clone(); 
match rt.put_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", Value::R(s6a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 239; continue 'run;
}
236 => {
s5a = match rt.get_static("org/joml/MemUtil$MemUtilUnsafe", "class$16", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 239; continue 'run;
}
239 => {
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 1i32;
s5a = match rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 2i32;
s5a = match rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 279; continue 'run;
}
259 => {
l0a = s0a.take();
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
269 => {
l0a = s0a.take();
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
279 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldException") { s0a = Some(thrown.0); pc = 259; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 269; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/MemUtil$MemUtilUnsafe",
    super_name: "org/joml/MemUtil$MemUtilNIO",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findBufferAddress", descriptor: "()J", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "class$", descriptor: "(Ljava/lang/String;)Ljava/lang/Class;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix4f", descriptor: "()J", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix4d", descriptor: "()J", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix4x3f", descriptor: "()J", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix3f", descriptor: "()J", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix3d", descriptor: "()J", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix3x2f", descriptor: "()J", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkMatrix2f", descriptor: "()J", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector4f", descriptor: "()J", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector4i", descriptor: "()J", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector3f", descriptor: "()J", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector3i", descriptor: "()J", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector2f", descriptor: "()J", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkVector2i", descriptor: "()J", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaredField", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/reflect/Field;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUnsafeInstance", descriptor: "()Lsun/misc/Unsafe;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4f;J)V", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4i;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3f;J)V", is_static: true, code: Some(m64 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3i;J)V", is_static: true, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2f;J)V", is_static: true, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m73 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4f;J)V", is_static: true, code: Some(m74 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTransposed", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4x3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2f;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4f;J)V", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4i;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;J)V", is_static: true, code: Some(m101 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3i;J)V", is_static: true, code: Some(m103 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;J)V", is_static: true, code: Some(m105 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2i;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2L;J)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix3f", descriptor: "(Lorg/joml/Quaternionf;J)V", is_static: true, code: Some(m109 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4f", descriptor: "(Lorg/joml/Quaternionf;J)V", is_static: true, code: Some(m110 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4x3f", descriptor: "(Lorg/joml/Quaternionf;J)V", is_static: true, code: Some(m111 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "throwNoDirectBufferException", descriptor: "()V", is_static: true, code: Some(m112 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m113 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m114 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkPut", descriptor: "(IZII)V", is_static: true, code: Some(m115 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m116 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m117 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4x3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m118 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putMatrix4x3f", descriptor: "(Lorg/joml/Quaternionf;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m119 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m120 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m121 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m122 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m123 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m124 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m125 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x4", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x3", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m142 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m143 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m144 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m145 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put4x3Transposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putfTransposed", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put3x4", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m205 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m206 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m209 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m210 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putf", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", is_static: false, code: Some(m215 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m216 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m217 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m218 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/LongBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Lorg/joml/Vector2L;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m225 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m226 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4f;II)F", is_static: false, code: Some(m227 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4f;IIF)Lorg/joml/Matrix4f;", is_static: false, code: Some(m228 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;II)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix4d;IID)Lorg/joml/Matrix4d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;II)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3f;IIF)Lorg/joml/Matrix3f;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;II)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lorg/joml/Matrix3d;IID)Lorg/joml/Matrix3d;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkGet", descriptor: "(IZII)V", is_static: true, code: Some(m244 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix4x3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix3x2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/FloatBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getf", descriptor: "(Lorg/joml/Matrix2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m264 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m265 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector4i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m268 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m269 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/IntBuffer;)V", is_static: false, code: Some(m272 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector3i;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m273 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/FloatBuffer;)V", is_static: false, code: Some(m274 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2f;ILjava/nio/ByteBuffer;)V", is_static: false, code: Some(m275 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/DoubleBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2d;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/IntBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lorg/joml/Vector2i;ILjava/nio/ByteBuffer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m280 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNSAFE", descriptor: "Lsun/misc/Unsafe;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ADDRESS", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix2f_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix3f_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix3d_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix4f_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix4d_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix4x3f_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Matrix3x2f_m00", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector4f_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector4i_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector3f_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector3i_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector2f_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "Vector2i_x", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "floatArrayOffset", descriptor: "J", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "class$0", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$1", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$2", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$3", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$4", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$5", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$6", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$7", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$8", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$9", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$10", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$11", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$12", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$13", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$14", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$15", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$16", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
