#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14a: Ref = None;
let mut l14i: i32 = 0i32;
let mut l15a: Ref = None;
let mut l15i: i32 = 0i32;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l2a = s0a.take();
s0a = l1a.clone();
s0i = match rt.invoke(Call::Virtual, "java/text/ParsePosition", "getIndex", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l3i = s0i;
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(4i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 45i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 28; continue 'run;
}
28 => {
l3i = l3i.wrapping_add(1i32);
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(2i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 45i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 52; continue 'run;
}
52 => {
l3i = l3i.wrapping_add(1i32);
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(2i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l6i = s0i;
s0i = 0i32;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
s0i = 0i32;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 84i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l11i = s0i;
s0i = l11i;
if s0i != 0 { pc = 134; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1i = l3i;
if s0i > s1i { pc = 134; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = match rt.new_object("java/util/GregorianCalendar") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2i = l4i;
s3i = l5i;
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s4i = l6i;
match rt.invoke(Call::Special, "java/util/GregorianCalendar", "<init>", "(III)V", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l12a = s0a.take();
s0a = l12a.clone();
s1i = 0i32;
match rt.invoke(Call::Virtual, "java/util/Calendar", "setLenient", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l1a.clone();
s1i = l3i;
match rt.invoke(Call::Virtual, "java/text/ParsePosition", "setIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l12a.clone();
s0a = match rt.invoke(Call::Virtual, "java/util/Calendar", "getTime", "()Ljava/util/Date;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
134 => {
s0i = l11i;
if s0i == 0 { pc = 355; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0a = l0a.clone();
l3i = l3i.wrapping_add(1i32);
s1i = l3i;
l3i = l3i.wrapping_add(2i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l7i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 58i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 166; continue 'run; }
pc = 163; continue 'run;
}
163 => {
l3i = l3i.wrapping_add(1i32);
pc = 166; continue 'run;
}
166 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(2i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l8i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = 58i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 190; continue 'run; }
pc = 187; continue 'run;
}
187 => {
l3i = l3i.wrapping_add(1i32);
pc = 190; continue 'run;
}
190 => {
s0a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1i = l3i;
if s0i <= s1i { pc = 355; continue 'run; }
pc = 198; continue 'run;
}
198 => {
s0a = l0a.clone();
s1i = l3i;
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l12i = s0i;
s0i = l12i;
s1i = 90i32;
if s0i == s1i { pc = 355; continue 'run; }
pc = 212; continue 'run;
}
212 => {
s0i = l12i;
s1i = 43i32;
if s0i == s1i { pc = 355; continue 'run; }
pc = 219; continue 'run;
}
219 => {
s0i = l12i;
s1i = 45i32;
if s0i == s1i { pc = 355; continue 'run; }
pc = 226; continue 'run;
}
226 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(2i32);
s2i = l3i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l9i = s0i;
s0i = l9i;
s1i = 59i32;
if s0i <= s1i { pc = 255; continue 'run; }
pc = 244; continue 'run;
}
244 => {
s0i = l9i;
s1i = 63i32;
if s0i >= s1i { pc = 255; continue 'run; }
pc = 251; continue 'run;
}
251 => {
s0i = 59i32;
l9i = s0i;
pc = 255; continue 'run;
}
255 => {
s0a = l0a.clone();
s1i = l3i;
s2i = 46i32;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 355; continue 'run; }
pc = 265; continue 'run;
}
265 => {
l3i = l3i.wrapping_add(1i32);
s0a = l0a.clone();
s1i = l3i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m8, &[Value::R(s0a.clone()), Value::I(s1i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l13i = s0i;
s0i = l13i;
s1i = l3i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s0i = match rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l14i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2i = l14i;
s0i = match rt.init("com/google/gson/internal/bind/util/ISO8601Utils").and_then(|()| rt.enter(crate::m1_library_gson::c195::m6, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l15i = s0i;
s0i = l14i;
s1i = l3i;
s0i = s0i.wrapping_sub(s1i);
pc = match s0i { 1i32 => 338, 2i32 => 328, _ => 348 }; continue 'run;
}
328 => {
s0i = l15i;
s1i = 10i32;
s0i = s0i.wrapping_mul(s1i);
l10i = s0i;
pc = 352; continue 'run;
}
338 => {
s0i = l15i;
s1i = 100i32;
s0i = s0i.wrapping_mul(s1i);
l10i = s0i;
pc = 352; continue 'run;
}
348 => {
s0i = l15i;
l10i = s0i;
pc = 352; continue 'run;
}
352 => {
s0i = l13i;
l3i = s0i;
pc = 355; continue 'run;
}
355 => {
s0a = l0a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1i = l3i;
if s0i > s1i { pc = 373; continue 'run; }
pc = 363; continue 'run;
}
363 => {
s0a = match rt.new_object("java/lang/IllegalArgumentException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("No time zone indicator"));
match rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
373 => {
s0a = None;
l12a = s0a.take();
s0a = l0a.clone();
s1i = l3i;
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l13i = s0i;
s0i = l13i;
s1i = 90i32;
if s0i != s1i { pc = 401; continue 'run; }
pc = 390; continue 'run;
}
390 => {
s0a = match rt.get_static("com/google/gson/internal/bind/util/ISO8601Utils", "TIMEZONE_UTC", "Ljava/util/TimeZone;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l12a = s0a.take();
l3i = l3i.wrapping_add(1i32);
pc = 638; continue 'run;
}
401 => {
s0i = l13i;
s1i = 43i32;
if s0i == s1i { pc = 415; continue 'run; }
pc = 408; continue 'run;
}
408 => {
s0i = l13i;
s1i = 45i32;
if s0i != s1i { pc = 605; continue 'run; }
pc = 415; continue 'run;
}
415 => {
s0a = l0a.clone();
s1i = l3i;
s0a = match rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l14a = s0a.take();
s0a = l14a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1i = 5i32;
if s0i < s1i { pc = 436; continue 'run; }
pc = 431; continue 'run;
}
431 => {
s0a = l14a.clone();
pc = 456; continue 'run;
}
436 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l14a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("00"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
pc = 456; continue 'run;
}
456 => {
l14a = s0a.take();
s0i = l3i;
s1a = l14a.clone();
s1i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0a = l14a.clone();
s1a = Some(rt.intern("+0000"));
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 486; continue 'run; }
pc = 476; continue 'run;
}
476 => {
s0a = l14a.clone();
s1a = Some(rt.intern("+00:00"));
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i == 0 { pc = 494; continue 'run; }
pc = 486; continue 'run;
}
486 => {
s0a = match rt.get_static("com/google/gson/internal/bind/util/ISO8601Utils", "TIMEZONE_UTC", "Ljava/util/TimeZone;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l12a = s0a.take();
pc = 602; continue 'run;
}
494 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = Some(rt.intern("GMT"));
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l14a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l15a = s0a.take();
s0a = l15a.clone();
s0a = match rt.invoke(Call::Static, "java/util/TimeZone", "getTimeZone", "(Ljava/lang/String;)Ljava/util/TimeZone;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l12a = s0a.take();
s0a = l12a.clone();
s0a = match rt.invoke(Call::Virtual, "java/util/TimeZone", "getID", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l16a = s0a.take();
s0a = l16a.clone();
s1a = l15a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 602; continue 'run; }
pc = 540; continue 'run;
}
540 => {
s0a = l16a.clone();
s1a = Some(rt.intern(":"));
s2a = Some(rt.intern(""));
s0a = match rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l17a = s0a.take();
s0a = l17a.clone();
s1a = l15a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 602; continue 'run; }
pc = 561; continue 'run;
}
561 => {
s0a = match rt.new_object("java/lang/IndexOutOfBoundsException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = Some(rt.intern("Mismatching time zone indicator: "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l15a.clone();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = Some(rt.intern(" given, resolves to "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l12a.clone();
s3a = match rt.invoke(Call::Virtual, "java/util/TimeZone", "getID", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
602 => {
pc = 638; continue 'run;
}
605 => {
s0a = match rt.new_object("java/lang/IndexOutOfBoundsException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = Some(rt.intern("Invalid time zone indicator '"));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3i = l13i;
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = Some(rt.intern("'"));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
638 => {
s0a = match rt.new_object("java/util/GregorianCalendar") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l12a.clone();
match rt.invoke(Call::Special, "java/util/GregorianCalendar", "<init>", "(Ljava/util/TimeZone;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l14a = s0a.take();
s0a = l14a.clone();
s1i = 0i32;
match rt.invoke(Call::Virtual, "java/util/Calendar", "setLenient", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 1i32;
s2i = l4i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 2i32;
s2i = l5i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 5i32;
s2i = l6i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 11i32;
s2i = l7i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 12i32;
s2i = l8i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 13i32;
s2i = l9i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s1i = 14i32;
s2i = l10i;
match rt.invoke(Call::Virtual, "java/util/Calendar", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l1a.clone();
s1i = l3i;
match rt.invoke(Call::Virtual, "java/text/ParsePosition", "setIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l14a.clone();
s0a = match rt.invoke(Call::Virtual, "java/util/Calendar", "getTime", "()Ljava/util/Date;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
728 => {
l3a = s0a.take();
s0a = l3a.clone();
l2a = s0a.take();
s0a = l0a.clone();
if s0a.is_some() { pc = 739; continue 'run; }
pc = 735; continue 'run;
}
735 => {
s0a = None;
pc = 763; continue 'run;
}
739 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 34i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 763; continue 'run;
}
763 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Exception", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 783; continue 'run; }
pc = 775; continue 'run;
}
775 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 815; continue 'run; }
pc = 783; continue 'run;
}
783 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 815; continue 'run;
}
815 => {
s0a = rt.new_object("java/text/ParseException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed to parse date ["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("]: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/text/ParsePosition", "getIndex", "()I", &[Value::R(s3a.clone())])?.i();
rt.invoke(Call::Special, "java/text/ParseException", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/text/ParseException", "initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IndexOutOfBoundsException") { s0a = Some(thrown.0); pc = 728; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 728; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IndexOutOfBoundsException") { s0a = Some(thrown.0); pc = 728; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 728; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 21; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = l2i;
if s0i != s1i { pc = 21; continue 'run; }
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

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i < 0 { pc = 17; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i > s1i { pc = 17; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 26; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
26 => {
s0i = l1i;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 93; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 10i32;
s0i = rt.invoke(Call::Static, "java/lang/Character", "digit", "(CI)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l5i = s0i;
s0i = l5i;
if s0i >= 0 { pc = 88; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid number: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s4i = l1i;
s5i = l2i;
s3a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
88 => {
s0i = l5i;
s0i = s0i.wrapping_neg();
l4i = s0i;
pc = 93; continue 'run;
}
93 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 167; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l0a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 10i32;
s0i = rt.invoke(Call::Static, "java/lang/Character", "digit", "(CI)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l5i = s0i;
s0i = l5i;
if s0i >= 0 { pc = 150; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid number: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s4i = l1i;
s5i = l2i;
s3a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
150 => {
s0i = l4i;
s1i = 10i32;
s0i = s0i.wrapping_mul(s1i);
l4i = s0i;
s0i = l4i;
s1i = l5i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
pc = 93; continue 'run;
}
167 => {
s0i = l4i;
s0i = s0i.wrapping_neg();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
l2i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 36; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s1i = 48i32;
if s0i < s1i { pc = 28; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = l3i;
s1i = 57i32;
if s0i <= s1i { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
30 => {
l2i = l2i.wrapping_add(1i32);
pc = 2; continue 'run;
}
36 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("UTC"));
s0a = rt.invoke(Call::Static, "java/util/TimeZone", "getTimeZone", "(Ljava/lang/String;)Ljava/util/TimeZone;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/util/ISO8601Utils", "TIMEZONE_UTC", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/util/ISO8601Utils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "format", descriptor: "(Ljava/util/Date;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "format", descriptor: "(Ljava/util/Date;Z)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "format", descriptor: "(Ljava/util/Date;ZLjava/util/TimeZone;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/lang/String;Ljava/text/ParsePosition;)Ljava/util/Date;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkOffset", descriptor: "(Ljava/lang/String;IC)Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseInt", descriptor: "(Ljava/lang/String;II)I", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "padInt", descriptor: "(Ljava/lang/StringBuilder;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOfNonDigit", descriptor: "(Ljava/lang/String;I)I", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UTC_ID", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str("UTC")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "TIMEZONE_UTC", descriptor: "Ljava/util/TimeZone;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
