#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/joml/Runtime", "class$0", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("java.lang.Math"));
s0a = match rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/Runtime", "class$0", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 21; continue 'run;
}
18 => {
s0a = match rt.get_static("org/joml/Runtime", "class$0", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("fma"));
s2i = 3i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 1i32;
s5a = match rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 2i32;
s5a = match rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
51 => {
l0a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 51; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/joml/Runtime", "class$1", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("java.lang.Float"));
s0a = match rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/Runtime", "class$1", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 21; continue 'run;
}
18 => {
s0a = match rt.get_static("org/joml/Runtime", "class$1", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("floatToRawIntBits"));
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
39 => {
l0a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 39; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/joml/Runtime", "class$2", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("java.lang.Double"));
s0a = match rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/Runtime", "class$2", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 21; continue 'run;
}
18 => {
s0a = match rt.get_static("org/joml/Runtime", "class$2", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("doubleToRawLongBits"));
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
39 => {
l0a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 39; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("org/joml/Runtime", "class$3", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = Some(rt.intern("java.lang.Long"));
s0a = match rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m1, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = s0a.clone(); 
match rt.put_static("org/joml/Runtime", "class$3", Value::R(s1a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 21; continue 'run;
}
18 => {
s0a = match rt.get_static("org/joml/Runtime", "class$3", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 21; continue 'run;
}
21 => {
s1a = Some(rt.intern("rotateLeft"));
s2i = 2i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 1i32;
s5a = match rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
45 => {
l0a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 45; continue 'run; } return Err(thrown); }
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0i = i32::MIN;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 99; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l0a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0i = l4i;
s1i = 69i32;
if s0i != s1i { pc = 40; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0i = l3i;
l2i = s0i;
pc = 86; continue 'run;
}
40 => {
s0i = l4i;
s1i = 32i32;
if s0i != s1i { pc = 64; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = l2i;
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 64; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l1a.clone();
s1i = 43i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(C)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 93; continue 'run;
}
64 => {
s0i = l4i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0i = l2i;
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 86; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l1a.clone();
s1i = 43i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(C)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 86; continue 'run;
}
86 => {
s0a = l1a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(C)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 93; continue 'run;
}
93 => {
l3i = l3i.wrapping_add(1i32);
pc = 13; continue 'run;
}
99 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
    l2a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s1a = Some(rt.intern(" NaN"));
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s1d = l0d;
s2d = f64::from_bits(0x0);
s1i = if s1d > s2d { 1 } else if s1d == s2d { 0 } else if s1d < s2d { -1 } else { -1 };
if s1i <= 0 { pc = 33; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s1a = Some(rt.intern(" +Inf"));
pc = 35; continue 'run;
}
33 => {
s1a = Some(rt.intern(" -Inf"));
pc = 35; continue 'run;
}
35 => {
s0a = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = l2a.clone();
s1d = l0d;
s0a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1d = f64::from_bits(0x0);
s0a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 20; continue 'run;
}
20 => {
s0i = l4i;
s1i = l2i;
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_sub(s2i);
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
if s0i >= s1i { pc = 46; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4i = l4i.wrapping_add(1i32);
pc = 20; continue 'run;
}
46 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1f: f32 = 0f32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
    l1f = args.get(1).map_or(0f32, |value| value.f());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1f = l1f;
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i == s1i { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0f = l0f;
s1f = l1f;
s0f = s0f - s1f;
s0f = rt.init("org/joml/Math").and_then(|()| rt.enter(crate::m10_library_joml::c109::m31, &[Value::F(s0f)]))?.f();
s1f = l2f;
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { 1 };
if s0i > 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 1i32;
pc = 27; continue 'run;
}
26 => {
s0i = 0i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m3, &[]))?.i();
rt.put_static("org/joml/Runtime", "HAS_floatToRawIntBits", Value::I(s0i))?;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m4, &[]))?.i();
rt.put_static("org/joml/Runtime", "HAS_doubleToRawLongBits", Value::I(s0i))?;
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m5, &[]))?.i();
rt.put_static("org/joml/Runtime", "HAS_Long_rotateLeft", Value::I(s0i))?;
s0i = rt.get_static("org/joml/Options", "USE_MATH_FMA", "Z")?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = rt.init("org/joml/Runtime").and_then(|()| rt.enter(crate::m10_library_joml::c62::m0, &[]))?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 1i32;
pc = 35; continue 'run;
}
34 => {
s0i = 0i32;
pc = 35; continue 'run;
}
35 => {
rt.put_static("org/joml/Runtime", "HAS_Math_fma", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Runtime",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "hasMathFma", descriptor: "()Z", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "class$", descriptor: "(Ljava/lang/String;)Ljava/lang/Class;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasFloatToRawIntBits", descriptor: "()Z", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasDoubleToRawLongBits", descriptor: "()Z", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasLongRotateLeft", descriptor: "()Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatToIntBits", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatToIntBits1_3", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatToIntBits1_2", descriptor: "(F)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleToLongBits", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleToLongBits1_3", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleToLongBits1_2", descriptor: "(D)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "formatNumbers", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "format", descriptor: "(DLjava/text/NumberFormat;)Ljava/lang/String;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "padLeft", descriptor: "(Ljava/text/NumberFormat;Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(FFF)Z", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(DDD)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "HAS_floatToRawIntBits", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "HAS_doubleToRawLongBits", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "HAS_Long_rotateLeft", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "HAS_Math_fma", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "class$0", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$1", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$2", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }, FieldInfo { name: "class$3", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
