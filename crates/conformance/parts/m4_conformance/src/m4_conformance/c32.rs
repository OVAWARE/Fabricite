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
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m3, &[]))?;
rt.init("conf/GameConformance").and_then(|()| rt.enter(crate::m4_conformance::c34::m2, &[]))?;
rt.init("conf/ConfigConformance").and_then(|()| rt.enter(crate::m4_conformance::c2::m2, &[]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l10a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l11i: i32 = 0i32;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l19a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l20i: i32 = 0i32;
let mut l21a: Ref = None;
let mut l22a: Ref = None;
let mut l23a: Ref = None;
let mut l24a: Ref = None;
let mut l25a: Ref = None;
let mut l26a: Ref = None;
let mut l26i: i32 = 0i32;
let mut l27a: Ref = None;
let mut l27i: i32 = 0i32;
let mut l28a: Ref = None;
let mut l28i: i32 = 0i32;
let mut l29a: Ref = None;
let mut l30a: Ref = None;
let mut l3d: f64 = 0f64;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2147483647i32;
l0i = s0i;
l0i = l0i.wrapping_add(1i32);
s0i = l0i;
s0a = rt.concat("overflow \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("div -3 rem -1 min/-1 -2147483648"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("shifts 2 -4 15 1099511627776 15"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0j = 27000000000i64;
l1j = s0j;
s0j = l1j;
s1j = l1j;
s2j = 7i64;
s1j = rt.lrem(s1j, s2j)?;
s0a = rt.concat("long \u{1} \u{1} 9223372036854775807 9223372036854775807", &[], &[(b'J', Value::J(s0j)), (b'J', Value::J(s1j))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("bits 48 255 240 -6"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0d = f64::from_bits(0x3fd3333333333334);
l3d = s0d;
s0d = l3d;
s1d = l3d;
s1f = s1d as f32;
s0a = rt.concat("double \u{1} \u{1} Infinity NaN -Infinity", &[], &[(b'D', Value::D(s0d)), (b'F', Value::F(s1f))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("casts 3 -3 0 2147483647 -9223372036854775808 -56 4464 A"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("float 1.5 33.333332 1.0E10 1.0E-5 1.23456789E8 1.0E7"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0d = f64::from_bits(0x0);
s1d = f64::from_bits(0x8000000000000000);
s0i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s0d), Value::D(s1d)])?.i();
s0a = rt.concat("compare false false true \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 97i32;
l5i = s0i;
s0i = l5i;
s1i = 2i32;
s0i = s0i.wrapping_add(s1i);
s0i = (s0i as u16) as i32;
l5i = s0i;
s0i = l5i;
s1i = l5i;
s2i = l5i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s2i = (s2i as u16) as i32;
s3i = 55i32;
s3i = rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(C)Z", &[Value::I(s3i)])?.i();
s0a = rt.concat("char \u{1} \u{1} \u{1} \u{1}", &[], &[(b'C', Value::I(s0i)), (b'I', Value::I(s1i)), (b'C', Value::I(s2i)), (b'Z', Value::I(s3i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 133; continue 'run;
}
133 => {
s0i = l7i;
s1i = 20i32;
if s0i >= s1i { pc = 179; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0i = l7i;
s1i = 3i32;
s0i = rt.irem(s0i, s1i)?;
if s0i != 0 { pc = 150; continue 'run; }
pc = 147; continue 'run;
}
147 => {
pc = 173; continue 'run;
}
150 => {
s0i = l7i;
s1i = 15i32;
if s0i <= s1i { pc = 160; continue 'run; }
pc = 157; continue 'run;
}
157 => {
pc = 179; continue 'run;
}
160 => {
s0a = l6a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 44i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 173; continue 'run;
}
173 => {
l7i = l7i.wrapping_add(1i32);
pc = 133; continue 'run;
}
179 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("loop \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 0i32;
l7i = s0i;
pc = 195; continue 'run;
}
195 => {
l7i = l7i.wrapping_add(7i32);
s0i = l7i;
s1i = 50i32;
if s0i < s1i { pc = 195; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0i = l7i;
s0a = rt.concat("do \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = l7i;
s1i = 50i32;
if s0i <= s1i { pc = 227; continue 'run; }
pc = 222; continue 'run;
}
222 => {
s0a = Some(rt.intern("big"));
pc = 229; continue 'run;
}
227 => {
s0a = Some(rt.intern("small"));
pc = 229; continue 'run;
}
229 => {
s1i = l7i;
s2i = 100i32;
if s1i <= s2i { pc = 240; continue 'run; }
pc = 236; continue 'run;
}
236 => {
s1i = 1i32;
pc = 252; continue 'run;
}
240 => {
s1i = l7i;
s2i = 40i32;
if s1i <= s2i { pc = 251; continue 'run; }
pc = 247; continue 'run;
}
247 => {
s1i = 2i32;
pc = 252; continue 'run;
}
251 => {
s1i = 3i32;
pc = 252; continue 'run;
}
252 => {
s0a = rt.concat("ternary \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 5i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 100i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = -3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
pc = 295; continue 'run;
}
295 => {
s0i = l10i;
s1i = l9i;
if s0i >= s1i { pc = 335; continue 'run; }
pc = 302; continue 'run;
}
302 => {
s0a = l8a.clone();
s1i = l10i;
s0i = rt.array_load(&s0a, s1i)?.i();
l11i = s0i;
s0i = l11i;
s1i = l11i;
s1a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m15, &[Value::I(s1i)]))?.r();
s2i = l11i;
s2i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m16, &[Value::I(s2i)]))?.i();
s0a = rt.concat("switch \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
l10i = l10i.wrapping_add(1i32);
pc = 295; continue 'run;
}
335 => {
s0i = 5i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("apple"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("pear"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("fig"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = Some(rt.intern("Aa"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = Some(rt.intern("BB"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
pc = 374; continue 'run;
}
374 => {
s0i = l10i;
s1i = l9i;
if s0i >= s1i { pc = 409; continue 'run; }
pc = 381; continue 'run;
}
381 => {
s0a = l8a.clone();
s1i = l10i;
s0a = rt.array_load(&s0a, s1i)?.r();
l11a = s0a.take();
s0a = l11a.clone();
s1a = l11a.clone();
s1i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m17, &[Value::R(s1a.clone())]))?.i();
s0a = rt.concat("string switch \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
l10i = l10i.wrapping_add(1i32);
pc = 374; continue 'run;
}
409 => {
s0a = rt.init("conf/Conformance$Color").and_then(|()| rt.enter(crate::m4_conformance::c12::m0, &[]))?.r();
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.array_length(&s0a)?;
l9i = s0i;
s0i = 0i32;
l10i = s0i;
pc = 422; continue 'run;
}
422 => {
s0i = l10i;
s1i = l9i;
if s0i >= s1i { pc = 473; continue 'run; }
pc = 429; continue 'run;
}
429 => {
s0a = l8a.clone();
s1i = l10i;
s0a = rt.array_load(&s0a, s1i)?.r();
l11a = s0a.take();
s0a = l11a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l11a.clone();
s1i = rt.invoke(Call::Virtual, "conf/Conformance$Color", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l11a.clone();
s2a = rt.invoke(Call::Virtual, "conf/Conformance$Color", "next", "()Lconf/Conformance$Color;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l11a.clone();
s3a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m18, &[Value::R(s3a.clone())]))?.r();
s0a = rt.concat("enum \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
l10i = l10i.wrapping_add(1i32);
pc = 422; continue 'run;
}
473 => {
s0a = rt.get_static("conf/Conformance$Color", "BLUE", "Lconf/Conformance$Color;")?.r();
s0a = rt.invoke(Call::Virtual, "conf/Conformance$Color", "name", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("conf/Conformance$Color", "RED", "Lconf/Conformance$Color;")?.r();
s2a = rt.get_static("conf/Conformance$Color", "BLUE", "Lconf/Conformance$Color;")?.r();
s1i = rt.invoke(Call::Virtual, "conf/Conformance$Color", "compareTo", "(Ljava/lang/Enum;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.concat("enum valueOf-free \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 5i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.new_object("conf/Conformance$Circle")?;
s4a = s3a.clone(); 
s5d = f64::from_bits(0x4000000000000000);
rt.enter(crate::m4_conformance::c10::m0, &[Value::R(s4a.clone()), Value::D(s5d)])?;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.new_object("conf/Conformance$Rect")?;
s4a = s3a.clone(); 
s5i = 3i32;
s6i = 4i32;
rt.enter(crate::m4_conformance::c27::m0, &[Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("text"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 42i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = None;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l8a = s0a.take();
s0a = l8a.clone();
l9a = s0a.take();
s0a = l9a.clone();
s0i = rt.array_length(&s0a)?;
l10i = s0i;
s0i = 0i32;
l11i = s0i;
pc = 556; continue 'run;
}
556 => {
s0i = l11i;
s1i = l10i;
if s0i >= s1i { pc = 589; continue 'run; }
pc = 563; continue 'run;
}
563 => {
s0a = l9a.clone();
s1i = l11i;
s0a = rt.array_load(&s0a, s1i)?.r();
l12a = s0a.take();
s0a = l12a.clone();
s0a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m19, &[Value::R(s0a.clone())]))?.r();
s0a = rt.concat("pattern \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
l11i = l11i.wrapping_add(1i32);
pc = 556; continue 'run;
}
589 => {
s0a = rt.new_object("conf/Conformance$Circle")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x3ff8000000000000);
rt.enter(crate::m4_conformance::c10::m0, &[Value::R(s1a.clone()), Value::D(s2d)])?;
l9a = s0a.take();
s0a = rt.new_object("conf/Conformance$Circle")?;
s1a = s0a.clone(); 
s2d = f64::from_bits(0x3ff8000000000000);
rt.enter(crate::m4_conformance::c10::m0, &[Value::R(s1a.clone()), Value::D(s2d)])?;
l10a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l9a.clone();
s2a = l10a.clone();
s1i = rt.invoke(Call::Virtual, "conf/Conformance$Circle", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = l9a.clone();
s2i = rt.invoke(Call::Virtual, "conf/Conformance$Circle", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l10a.clone();
s3i = rt.invoke(Call::Virtual, "conf/Conformance$Circle", "hashCode", "()I", &[Value::R(s3a.clone())])?.i();
if s2i != s3i { pc = 642; continue 'run; }
pc = 638; continue 'run;
}
638 => {
s2i = 1i32;
pc = 643; continue 'run;
}
642 => {
s2i = 0i32;
pc = 643; continue 'run;
}
643 => {
s3a = rt.new_object("conf/Conformance$Rect")?;
s4a = s3a.clone(); 
s5i = 2i32;
s6i = 5i32;
rt.enter(crate::m4_conformance::c27::m0, &[Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s0a = rt.concat("record \u{1} eq \u{1} hash \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("conf/Conformance$Dog")?;
s1a = s0a.clone(); 
rt.enter(crate::m4_conformance::c16::m0, &[Value::R(s1a.clone())])?;
s1a = rt.new_object("conf/Conformance$Puppy")?;
s2a = s1a.clone(); 
rt.enter(crate::m4_conformance::c26::m0, &[Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
pc = 691; continue 'run;
}
691 => {
s0a = l12a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 729; continue 'run; }
pc = 701; continue 'run;
}
701 => {
s0a = l12a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Animal")?;
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("virtual \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 691; continue 'run;
}
729 => {
s0a = rt.new_object("conf/Conformance$Rect")?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 3i32;
rt.enter(crate::m4_conformance::c27::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
l12a = s0a.take();
s0a = l12a.clone();
s0a = rt.invoke(Call::Interface, "conf/Conformance$Shape", "label", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("default method \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 10i32;
s1i = 0i32;
s0a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m20, &[Value::I(s0i), Value::I(s1i)]))?.r();
s1i = 10i32;
s2i = 3i32;
s1a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m20, &[Value::I(s1i), Value::I(s2i)]))?.r();
s0a = rt.concat("catch \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = match rt.new_object("conf/Conformance$Boom") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("custom"));
s3i = 7i32;
match rt.enter(crate::m4_conformance::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
787 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "conf/Conformance$Boom", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l13a.clone();
s1i = rt.get_field("conf/Conformance$Boom", "code", "I", &s1a)?.i();
s0a = rt.concat("boom \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 1i32;
s0i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m21, &[Value::I(s0i)]))?.i();
s1i = 0i32;
s1i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m21, &[Value::I(s1i)]))?.i();
s2i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s0a = rt.concat("finally \u{1} \u{1} counter \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("s"));
l13a = s0a.take();
s0a = l13a.clone();
s0a = match rt.check_cast(s0a.take(), "java/lang/Integer") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l14a = s0a.take();
s0a = Some(rt.intern("no"));
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 855; continue 'run;
}
847 => {
l13a = s0a.take();
s0a = Some(rt.intern("cce caught"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 855; continue 'run;
}
855 => {
s0i = 2i32;
s0a = match rt.new_array(b'I', s0i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
l13a = s0a.take();
s0a = l13a.clone();
s1i = 5i32;
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 883; continue 'run;
}
868 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/ArrayIndexOutOfBoundsException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("aioobe \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 883; continue 'run;
}
883 => {
s0a = None;
l13a = s0a.take();
s0a = l13a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.i();
pc = 903; continue 'run;
}
895 => {
l13a = s0a.take();
s0a = Some(rt.intern("npe caught"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 903; continue 'run;
}
903 => {
s0a = Some(rt.intern("x1"));
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.i();
pc = 928; continue 'run;
}
913 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/NumberFormatException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("nfe \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 928; continue 'run;
}
928 => {
s0i = 3i32;
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m22, &[Value::I(s0i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
pc = 950; continue 'run;
}
935 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/IllegalStateException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("nested \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 950; continue 'run;
}
950 => {
s0i = 3i32;
s1i = 4i32;
s0a = rt.new_multi_array("[[I", &[s0i, s1i])?;
l13a = s0a.take();
s0a = l13a.clone();
s1i = 1i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s1i = 2i32;
s2i = 5i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l13a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l13a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s1i = rt.array_length(&s1a)?;
s2a = l13a.clone();
s3i = 1i32;
s2a = rt.array_load(&s2a, s3i)?.r();
s3i = 2i32;
s2i = rt.array_load(&s2a, s3i)?.i();
s3a = l13a.clone();
s4i = 1i32;
s3a = rt.array_load(&s3a, s4i)?.r();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([I)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s0a = rt.concat("grid \u{1}x\u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 3i32;
s0a = rt.new_array(b'J', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3j = 3i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3j = 1i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3j = 2i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
l14a = s0a.take();
s0i = 2i32;
s0a = rt.new_array(b'D', s0i)?;
l15a = s0a.take();
s0a = l15a.clone();
s1i = 1i32;
s2d = f64::from_bits(0x4004000000000000);
rt.array_store(&s0a, s1i, Value::D(s2d))?;
s0a = l14a.clone();
s1i = 0i32;
s0j = rt.array_load(&s0a, s1i)?.j();
s1a = l15a.clone();
s2i = 1i32;
s1d = rt.array_load(&s1a, s2i)?.d();
s2i = 2i32;
s3i = 3i32;
s4i = 1i32;
s2a = rt.new_multi_array("[[[Z", &[s2i, s3i, s4i])?;
s2i = rt.array_length(&s2a)?;
s3i = 2i32;
s3a = rt.new_array(b'C', s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6i = 104i32;
rt.array_store(&s4a, s5i, Value::I(s6i))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6i = 105i32;
rt.array_store(&s4a, s5i, Value::I(s6i))?;
s3i = rt.array_length(&s3a)?;
s0a = rt.concat("arrays \u{1} \u{1} \u{1} \u{1}", &[], &[(b'J', Value::J(s0j)), (b'D', Value::D(s1d)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("the quick brown fox"));
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l16a = s0a.take();
s0a = l16a.clone();
s0i = rt.array_length(&s0a)?;
s1a = Some(rt.intern("-"));
s2a = l16a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "join", "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.concat("split \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m50, descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true }, vec![]);
l17a = s0a.take();
s0a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Integer", name: "sum", descriptor: "(II)I" }, vec![]);
l18a = s0a.take();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/ArrayList", descriptor: "()V" }, vec![]);
l19a = s0a.take();
s0i = 10i32;
l20i = s0i;
s0i = l20i;
s0a = rt.make_lambda("java/util/function/IntUnaryOperator", "applyAsInt", "(I)I", Target::Mod { code: crate::m4_conformance::c32::m49, descriptor: "(II)I", is_static: true }, vec![Value::I(s0i)]);
l21a = s0a.take();
s0a = l17a.clone();
s1i = 7i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l18a.clone();
s2i = 3i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 4i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l19a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/util/List")?;
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l21a.clone();
s4i = 5i32;
s3i = rt.invoke(Call::Interface, "java/util/function/IntUnaryOperator", "applyAsInt", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s4a = l17a.clone();
s5a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m48, descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true }, vec![]);
s4a = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m23, &[Value::R(s4a.clone()), Value::R(s5a.clone())]))?.r();
s5i = 3i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
s4a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("lambda \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'I', Value::I(s3i)), (b'L', Value::R(s4a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("java/lang/Runnable", "run", "()V", Target::Mod { code: crate::m4_conformance::c32::m47, descriptor: "()V", is_static: true }, vec![]);
l22a = s0a.take();
s0a = l22a.clone();
rt.invoke(Call::Interface, "java/lang/Runnable", "run", "()V", &[Value::R(s0a.clone())])?;
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s0a = rt.concat("runnable \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Outside { call: Call::Virtual, owner: "java/lang/String", name: "length", descriptor: "()I" }, vec![]);
s0a = rt.invoke(Call::Static, "java/util/Comparator", "comparingInt", "(Ljava/util/function/ToIntFunction;)Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
l23a = s0a.take();
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l24a = s0a.take();
s0a = Some(rt.intern("a b a c b a"));
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l25a = s0a.take();
s0a = l25a.clone();
s0i = rt.array_length(&s0a)?;
l26i = s0i;
s0i = 0i32;
l27i = s0i;
pc = 1278; continue 'run;
}
1278 => {
s0i = l27i;
s1i = l26i;
if s0i >= s1i { pc = 1317; continue 'run; }
pc = 1285; continue 'run;
}
1285 => {
s0a = l25a.clone();
s1i = l27i;
s0a = rt.array_load(&s0a, s1i)?.r();
l28a = s0a.take();
s0a = l24a.clone();
s1a = l28a.clone();
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Integer", name: "sum", descriptor: "(II)I" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/Map", "merge", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
l27i = l27i.wrapping_add(1i32);
pc = 1278; continue 'run;
}
1317 => {
s0a = l24a.clone();
s1a = Some(rt.intern("a"));
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l24a.clone();
s2a = Some(rt.intern("b"));
s1a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l24a.clone();
s3a = Some(rt.intern("z"));
s4i = -1i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s2a = rt.invoke(Call::Interface, "java/util/Map", "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l24a.clone();
s3i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l24a.clone();
s5a = Some(rt.intern("c"));
s4i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s0a = rt.concat("map \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i)), (b'Z', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2i = 5i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 3i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 9i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s5i = 1i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l25a = s0a.take();
s0a = l25a.clone();
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l25a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("sorted \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l25a.clone();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m4_conformance::c32::m46, descriptor: "(Ljava/lang/Integer;)Z", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "java/util/List", "removeIf", "(Ljava/util/function/Predicate;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l25a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l25a.clone();
s2i = 3i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = l25a.clone();
s3i = 3i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "indexOf", "(Ljava/lang/Object;)I", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s0a = rt.concat("removeIf \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i)), (b'I', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l26a = s0a.take();
s0a = l26a.clone();
s1a = Some(rt.intern("x"));
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l26a.clone();
s1a = Some(rt.intern("x"));
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l26a.clone();
s1a = Some(rt.intern("y"));
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l26a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.concat("set \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l25a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l27a = s0a.take();
s0i = 0i32;
l28i = s0i;
pc = 1549; continue 'run;
}
1549 => {
s0a = l27a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 1580; continue 'run; }
pc = 1559; continue 'run;
}
1559 => {
s0i = l28i;
s1a = l27a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l28i = s0i;
pc = 1549; continue 'run;
}
1580 => {
s0i = l28i;
s0a = rt.concat("iterator \u{1}", &[], &[(b'I', Value::I(s0i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("v"));
s0a = rt.invoke(Call::Static, "java/util/Optional", "of", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
l29a = s0a.take();
s0a = l29a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m45, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("none"));
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElse", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
s1i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s1a.clone())])?.i();
s0a = rt.concat("optional \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("  Hello, World  "));
l30a = s0a.take();
s0a = l30a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l30a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l30a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l30a.clone();
s4a = Some(rt.intern("World"));
s3i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;)I", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4a = l30a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5i = 7i32;
s4a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s4a.clone()), Value::I(s5i)])?.r();
s5a = l30a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6i = 4i32;
s5i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s5a.clone()), Value::I(s6i)])?.i();
s6a = Some(rt.intern("abc"));
s7a = Some(rt.intern("abd"));
s6i = rt.invoke(Call::Virtual, "java/lang/String", "compareTo", "(Ljava/lang/String;)I", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?.i();
s7a = Some(rt.intern("hi"));
s8i = 3i32;
s7a = rt.invoke(Call::Virtual, "java/lang/String", "repeat", "(I)Ljava/lang/String;", &[Value::R(s7a.clone()), Value::I(s8i)])?.r();
s0a = rt.concat("string [\u{1}] \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i)), (b'L', Value::R(s4a.clone())), (b'C', Value::I(s5i)), (b'I', Value::I(s6i)), (b'L', Value::R(s7a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("%d-%s-%.2f"));
s1i = 3i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4i = 5i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(rt.intern("x"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 2i32;
s4d = f64::from_bits(0x400921f9f01b866e);
s4a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s4d)])?.r();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("a,b,,c"));
s2a = Some(rt.intern(","));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1i = rt.array_length(&s1a)?;
s2a = Some(rt.intern("Hello"));
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s3a = Some(rt.intern(""));
s3i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s3a.clone())])?.i();
s0a = rt.concat("format \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'Z', Value::I(s3i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("abc"));
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "reverse", "()Ljava/lang/StringBuilder;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2i = 1i32;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2i = 99i32;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2d = f64::from_bits(0x4004000000000000);
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::D(s2d)])?.r();
s2i = 1i32;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2a = None;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("builder \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 127i32;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
s1i = 127i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1j = 5i64;
s1a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s1j)])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Long", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s2a = Some(rt.intern("TRUE"));
s2i = rt.invoke(Call::Static, "java/lang/Boolean", "parseBoolean", "(Ljava/lang/String;)Z", &[Value::R(s2a.clone())])?.i();
s3i = 255i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "toHexString", "(I)Ljava/lang/String;", &[Value::I(s3i)])?.r();
s0a = rt.concat("boxing \u{1} \u{1} \u{1} \u{1} 2147483647", &[], &[(b'Z', Value::I(s0i)), (b'I', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 20i32;
s0i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m24, &[Value::I(s0i)]))?.i();
s1i = 20i32;
s1j = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m25, &[Value::I(s1i)]))?.j();
s0a = rt.concat("fib \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'J', Value::J(s1j))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 3i32;
s1i = 9i32;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
s1d = f64::from_bits(0xc012000000000000);
s1d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s1d)])?.d();
s2d = f64::from_bits(0x4062000000000000);
s2d = rt.invoke(Call::Static, "java/lang/Math", "sqrt", "(D)D", &[Value::D(s2d)])?.d();
s3d = f64::from_bits(0x4000000000000000);
s4d = f64::from_bits(0x4024000000000000);
s3d = rt.invoke(Call::Static, "java/lang/Math", "pow", "(DD)D", &[Value::D(s3d), Value::D(s4d)])?.d();
s4d = f64::from_bits(0x4004000000000000);
s4j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s4d)])?.j();
s5d = f64::from_bits(0xc004000000000000);
s5j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s5d)])?.j();
s6i = -7i32;
s7i = 3i32;
s6i = rt.invoke(Call::Static, "java/lang/Math", "floorMod", "(II)I", &[Value::I(s6i), Value::I(s7i)])?.i();
s0a = rt.concat("math \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'D', Value::D(s1d)), (b'D', Value::D(s2d)), (b'D', Value::D(s3d)), (b'J', Value::J(s4j)), (b'J', Value::J(s5j)), (b'I', Value::I(s6i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m4, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m13, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m14, &[]))?;
s0a = Some(rt.intern("done"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "conf/Conformance$Boom") { s0a = Some(thrown.0); pc = 787; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 847; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArrayIndexOutOfBoundsException") { s0a = Some(thrown.0); pc = 868; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 895; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 913; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalStateException") { s0a = Some(thrown.0); pc = 935; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l19a: Ref = None;
let mut l1a: Ref = None;
let mut l20a: Ref = None;
let mut l21a: Ref = None;
let mut l22a: Ref = None;
let mut l23a: Ref = None;
let mut l24a: Ref = None;
let mut l25a: Ref = None;
let mut l26a: Ref = None;
let mut l27a: Ref = None;
let mut l28a: Ref = None;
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
let mut s0j: i64 = 0i64;
let mut s10i: i32 = 0i32;
let mut s11a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
let mut s8i: i32 = 0i32;
let mut s9a: Ref = None;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("a1b22c333d"));
s1a = Some(rt.intern("\\d+"));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("x, y ,z"));
s2a = Some(rt.intern("\\s*,\\s*"));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = Some(rt.intern("a:b:c"));
s3a = Some(rt.intern(":"));
s4i = 2i32;
s2a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;I)[Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern("boo:and:foo"));
s4a = Some(rt.intern("o"));
s5i = -1i32;
s3a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;I)[Ljava/lang/String;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.r();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = Some(rt.intern("abc"));
s5a = Some(rt.intern(""));
s4a = rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;)[Ljava/lang/String;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("regex split \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("hello world"));
s1a = Some(rt.intern("(\\w+) (\\w+)"));
s2a = Some(rt.intern("$2 $1"));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = Some(rt.intern("aaa"));
s2a = Some(rt.intern("a"));
s3a = Some(rt.intern("b"));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "replaceFirst", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = Some(rt.intern("a.b.c"));
s3a = Some(rt.intern("\\."));
s4a = Some(rt.intern("\\$"));
s2a = rt.invoke(Call::Virtual, "java/lang/String", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = Some(rt.intern("Tab\tHere"));
s4a = Some(rt.intern("\\s"));
s5a = Some(rt.intern("_"));
s3a = rt.invoke(Call::Virtual, "java/lang/String", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = Some(rt.intern("x"));
s5a = Some(rt.intern(""));
s6a = Some(rt.intern("-"));
s4a = rt.invoke(Call::Virtual, "java/lang/String", "replaceAll", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s0a = rt.concat("regex replace \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("abc123"));
s1a = Some(rt.intern("[a-z]+\\d+"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = Some(rt.intern("abc"));
s2a = Some(rt.intern("ab"));
s1i = rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = Some(rt.intern("ABC"));
s3a = Some(rt.intern("(?i)abc"));
s2i = rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s3a = Some(rt.intern("a+b"));
s4a = Some(rt.intern("a+b"));
s4a = rt.invoke(Call::Static, "java/util/regex/Pattern", "quote", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4a = Some(rt.intern("Hello"));
s5a = Some(rt.intern("\\p{Upper}\\p{Lower}+"));
s4i = rt.invoke(Call::Virtual, "java/lang/String", "matches", "(Ljava/lang/String;)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s0a = rt.concat("regex matches \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'Z', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("(?<key>\\w+)=(?<val>\\d+)"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("a=1, bb=22, ccc=333"));
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
pc = 215; continue 'run;
}
215 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "find", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 280; continue 'run; }
pc = 222; continue 'run;
}
222 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = Some(rt.intern("key"));
s1a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "group", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 58i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s2i = 2i32;
s1a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "group", "(I)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 64i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "start", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 45i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s2i = 1i32;
s1i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "end", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 32i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 215; continue 'run;
}
280 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "groupCount", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.concat("matcher \u{1}\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("&([0-9a-f])"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("&aHi &bthere"));
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
pc = 317; continue 'run;
}
317 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "find", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 343; continue 'run; }
pc = 324; continue 'run;
}
324 => {
s0a = l2a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s3i = 1i32;
s2a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "group", "(I)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.concat("<\u{1}>", &[], &[(b'L', Value::R(s2a.clone()))])?;
s0a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "appendReplacement", "(Ljava/lang/StringBuffer;Ljava/lang/String;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 317; continue 'run;
}
343 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "appendTail", "(Ljava/lang/StringBuffer;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("o"));
s1a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s1a.clone())])?.r();
s2a = Some(rt.intern("foo"));
s1a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m44, descriptor: "(Ljava/util/regex/MatchResult;)Ljava/lang/String;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "replaceAll", "(Ljava/util/function/Function;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("\\d"));
s2a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "asPredicate", "()Ljava/util/function/Predicate;", &[Value::R(s2a.clone())])?.r();
s3a = Some(rt.intern("a1"));
s2i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s3a = Some(rt.intern("\\d"));
s3a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "asMatchPredicate", "()Ljava/util/function/Predicate;", &[Value::R(s3a.clone())])?.r();
s4a = Some(rt.intern("a1"));
s3i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s0a = rt.concat("append \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("^b"));
s1i = 8i32;
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;I)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern("a\nb"));
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "find", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = Some(rt.intern("A.B"));
s2i = 34i32;
s1a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;I)Ljava/util/regex/Pattern;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2a = Some(rt.intern("a\nb"));
s1a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "matches", "()Z", &[Value::R(s1a.clone())])?.i();
s2a = Some(rt.intern("[^abc]+"));
s3a = Some(rt.intern("xyz"));
s2i = rt.invoke(Call::Static, "java/util/regex/Pattern", "matches", "(Ljava/lang/String;Ljava/lang/CharSequence;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s0a = rt.concat("pattern flags \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("(unclosed"));
s0a = match rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = Some(rt.intern("no error"));
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 490; continue 'run;
}
482 => {
l4a = s0a.take();
s0a = Some(rt.intern("syntax error caught"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 490; continue 'run;
}
490 => {
s0a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m4_conformance::c32::m43, descriptor: "(Ljava/lang/String;)Z", is_static: true }, vec![]);
l4a = s0a.take();
s0a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m4_conformance::c32::m42, descriptor: "(Ljava/lang/String;)Z", is_static: true }, vec![]);
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Predicate", "and", "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("apple"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = l4a.clone();
s2a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Predicate", "and", "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("axe"));
s1i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = l4a.clone();
s3a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/function/Predicate", "or", "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("axe"));
s2i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s3a = l4a.clone();
s3a = rt.invoke(Call::Interface, "java/util/function/Predicate", "negate", "()Ljava/util/function/Predicate;", &[Value::R(s3a.clone())])?.r();
s4a = Some(rt.intern("axe"));
s3i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4a = l4a.clone();
s4a = rt.invoke(Call::Static, "java/util/function/Predicate", "not", "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", &[Value::R(s4a.clone())])?.r();
s5a = Some(rt.intern("pear"));
s4i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s5a = Some(rt.intern("x"));
s5a = rt.invoke(Call::Static, "java/util/function/Predicate", "isEqual", "(Ljava/lang/Object;)Ljava/util/function/Predicate;", &[Value::R(s5a.clone())])?.r();
s6a = Some(rt.intern("x"));
s5i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.i();
s0a = rt.concat("predicates \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'Z', Value::I(s4i)), (b'Z', Value::I(s5i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m41, descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true }, vec![]);
l6a = s0a.take();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m40, descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true }, vec![]);
l7a = s0a.take();
s0a = l6a.clone();
s1a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 5i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l6a.clone();
s2a = l7a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "compose", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2i = 5i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s3a = Some(rt.intern("same"));
s2a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s0a = rt.concat("functions \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l8a = s0a.take();
s0a = l8a.clone();
s1a = s0a.clone(); 
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Interface, owner: "java/util/List", name: "add", descriptor: "(Ljava/lang/Object;)Z" }, vec![Value::R(s0a.clone())]);
l9a = s0a.take();
s0a = l9a.clone();
s1a = l8a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m4_conformance::c32::m39, descriptor: "(Ljava/util/List;Ljava/lang/String;)V", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/function/Consumer", "andThen", "(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("q"));
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l8a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("consumers \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("conformance-tmp"));
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/String", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l10a = s0a.take();
s0a = l10a.clone();
s1a = Some(rt.intern("sub"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = 0i32;
s1a = match rt.new_ref_array("java/nio/file/attribute/FileAttribute", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "createDirectories", "(Ljava/nio/file/Path;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = l10a.clone();
s1a = Some(rt.intern("sub"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("data.txt"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l11a = s0a.take();
s0a = l11a.clone();
s1a = Some(rt.intern("line one\nline two\n"));
s2i = 0i32;
s2a = match rt.new_ref_array("java/nio/file/OpenOption", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "writeString", "(Ljava/nio/file/Path;Ljava/lang/CharSequence;[Ljava/nio/file/OpenOption;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = l11a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/nio/file/LinkOption", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0i = match rt.invoke(Call::Static, "java/nio/file/Files", "exists", "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1a = l11a.clone();
s1a = match rt.invoke(Call::Static, "java/nio/file/Files", "readAllLines", "(Ljava/nio/file/Path;)Ljava/util/List;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l11a.clone();
s2j = match rt.invoke(Call::Static, "java/nio/file/Files", "size", "(Ljava/nio/file/Path;)J", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
s3a = l11a.clone();
s3a = match rt.invoke(Call::Interface, "java/nio/file/Path", "getFileName", "()Ljava/nio/file/Path;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = l11a.clone();
s4a = match rt.invoke(Call::Interface, "java/nio/file/Path", "getParent", "()Ljava/nio/file/Path;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = match rt.invoke(Call::Interface, "java/nio/file/Path", "getFileName", "()Ljava/nio/file/Path;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("files \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'J', Value::J(s2j)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l10a.clone();
s1a = Some(rt.intern("w.txt"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = 0i32;
s1a = match rt.new_ref_array("java/nio/file/OpenOption", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "newBufferedWriter", "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/BufferedWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l12a = s0a.take();
s0a = l12a.clone();
s1a = Some(rt.intern("alpha"));
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l12a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "newLine", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l12a.clone();
s1a = Some(rt.intern("beta"));
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
s0a = l12a.clone();
if s0a.is_none() { pc = 937; continue 'run; }
pc = 902; continue 'run;
}
902 => {
s0a = l12a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 937; continue 'run;
}
910 => {
l13a = s0a.take();
s0a = l12a.clone();
if s0a.is_none() { pc = 934; continue 'run; }
pc = 917; continue 'run;
}
917 => {
s0a = l12a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 934; continue 'run;
}
925 => {
l14a = s0a.take();
s0a = l13a.clone();
s1a = l14a.clone();
match rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 934; continue 'run;
}
934 => {
s0a = l13a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
937 => {
s0a = l10a.clone();
s1a = Some(rt.intern("w.txt"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "newBufferedReader", "(Ljava/nio/file/Path;)Ljava/io/BufferedReader;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l12a = s0a.take();
s0a = l12a.clone();
s0a = match rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1a = l12a.clone();
s1a = match rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s2a = l12a.clone();
s2a = match rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s0a = match rt.concat("reader \u{1}|\u{1}|\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
s0a = l12a.clone();
if s0a.is_none() { pc = 1015; continue 'run; }
pc = 980; continue 'run;
}
980 => {
s0a = l12a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedReader", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1015; continue 'run;
}
988 => {
l13a = s0a.take();
s0a = l12a.clone();
if s0a.is_none() { pc = 1012; continue 'run; }
pc = 995; continue 'run;
}
995 => {
s0a = l12a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedReader", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
pc = 1012; continue 'run;
}
1003 => {
l14a = s0a.take();
s0a = l13a.clone();
s1a = l14a.clone();
match rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1012; continue 'run;
}
1012 => {
s0a = l13a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
1015 => {
s0a = match rt.new_object("java/io/File") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l10a.clone();
s2a = match rt.invoke(Call::Interface, "java/nio/file/Path", "toFile", "()Ljava/io/File;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = Some(rt.intern("legacy.txt"));
match rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/io/File;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l12a = s0a.take();
s0a = match rt.new_object("java/io/FileWriter") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l12a.clone();
match rt.invoke(Call::Special, "java/io/FileWriter", "<init>", "(Ljava/io/File;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l13a = s0a.take();
s0a = l13a.clone();
s1a = Some(rt.intern("old"));
match rt.invoke(Call::Virtual, "java/io/FileWriter", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } };
s0a = l13a.clone();
match rt.invoke(Call::Virtual, "java/io/FileWriter", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1083; continue 'run;
}
1061 => {
l14a = s0a.take();
s0a = l13a.clone();
match rt.invoke(Call::Virtual, "java/io/FileWriter", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } };
pc = 1080; continue 'run;
}
1071 => {
l15a = s0a.take();
s0a = l14a.clone();
s1a = l15a.clone();
match rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1080; continue 'run;
}
1080 => {
s0a = l14a.clone();
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
1083 => {
s0a = l12a.clone();
s0i = match rt.invoke(Call::Virtual, "java/io/File", "exists", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1a = l12a.clone();
s1a = match rt.invoke(Call::Virtual, "java/io/File", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l12a.clone();
s2j = match rt.invoke(Call::Virtual, "java/io/File", "length", "()J", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
s3a = match rt.new_object("java/io/File") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s4a = s3a.clone(); 
s5a = Some(rt.intern("conformance-tmp/missing"));
match rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3i = match rt.invoke(Call::Virtual, "java/io/File", "exists", "()Z", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = match rt.concat("file \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'J', Value::J(s2j)), (b'Z', Value::I(s3i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l10a.clone();
s1a = Some(rt.intern("nope"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "java/nio/file/Files", "readString", "(Ljava/nio/file/Path;)Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } }.r();
pc = 1154; continue 'run;
}
1136 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("missing file \u{1}", &[], &[(b'L', Value::R(s0a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1154; continue 'run;
}
1154 => {
s0a = l11a.clone();
match rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l10a.clone();
s1a = Some(rt.intern("w.txt"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l12a.clone();
s0i = match rt.invoke(Call::Virtual, "java/io/File", "delete", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = l10a.clone();
s1a = Some(rt.intern("sub"));
s0a = match rt.invoke(Call::Interface, "java/nio/file/Path", "resolve", "(Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l10a.clone();
match rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l10a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/nio/file/LinkOption", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0i = match rt.invoke(Call::Static, "java/nio/file/Files", "exists", "(Ljava/nio/file/Path;[Ljava/nio/file/LinkOption;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = match rt.concat("cleaned \u{1}", &[], &[(b'Z', Value::I(s0i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 1231; continue 'run;
}
1216 => {
l10a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("io failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 1231; continue 'run;
}
1231 => {
s0a = rt.new_object("java/io/StringWriter")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/io/StringWriter", "<init>", "()V", &[Value::R(s1a.clone())])?;
l10a = s0a.take();
s0a = rt.new_object("java/io/PrintWriter")?;
s1a = s0a.clone(); 
s2a = l10a.clone();
rt.invoke(Call::Special, "java/io/PrintWriter", "<init>", "(Ljava/io/Writer;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l11a = s0a.take();
s0a = l11a.clone();
s1a = Some(rt.intern("p"));
rt.invoke(Call::Virtual, "java/io/PrintWriter", "print", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l11a.clone();
s1i = 42i32;
rt.invoke(Call::Virtual, "java/io/PrintWriter", "println", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l11a.clone();
rt.invoke(Call::Virtual, "java/io/PrintWriter", "flush", "()V", &[Value::R(s0a.clone())])?;
s0a = l10a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/StringWriter", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("printwriter \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("line.separator"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1a = Some(rt.intern("nope"));
s2a = Some(rt.intern("fallback"));
s1a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("file.separator"));
s2a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("properties \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l12a = s0a.take();
s0a = l12a.clone();
l13a = s0a.take();
s0a = l13a.clone();
s1i = 44i32;
s0a = match rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(C)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s1a = Some(rt.intern("ab"));
s0a = match rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s1a = Some(rt.intern("xyz"));
s2i = 1i32;
s3i = 2i32;
s0a = match rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s0a = match rt.new_object("conf/Conformance$1") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
s1a = s0a.clone(); 
s2a = l12a.clone();
match rt.enter(crate::m4_conformance::c3::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
l14a = s0a.take();
s0a = l14a.clone();
s1a = Some(rt.intern("5"));
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
s0a = l14a.clone();
s1i = 33i32;
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
s0a = l14a.clone();
s1a = Some(rt.intern("q"));
s0a = match rt.invoke(Call::Virtual, "java/io/Writer", "append", "(Ljava/lang/CharSequence;)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s1i = 114i32;
s0a = match rt.invoke(Call::Virtual, "java/io/Writer", "append", "(C)Ljava/io/Writer;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s0a = l14a.clone();
s1a = Some(rt.intern("hello"));
s2i = 1i32;
s3i = 3i32;
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;II)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
pc = 1421; continue 'run;
}
1413 => {
l13a = s0a.take();
s0a = Some(rt.intern("append failed"));
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 1421; continue 'run;
}
1421 => {
s0a = rt.new_object("conf/Conformance$2")?;
s1a = s0a.clone(); 
rt.enter(crate::m4_conformance::c4::m0, &[Value::R(s1a.clone())])?;
l13a = s0a.take();
s0a = l12a.clone();
s1a = l13a.clone();
s2i = 1i32;
s3i = 3i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1i = 124i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l12a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("appendable \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0j = 90i64;
s0a = rt.invoke(Call::Static, "java/time/Duration", "ofMinutes", "(J)Ljava/time/Duration;", &[Value::J(s0j)])?.r();
s1j = 5i64;
s0a = rt.invoke(Call::Virtual, "java/time/Duration", "plusSeconds", "(J)Ljava/time/Duration;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1j = 250i64;
s0a = rt.invoke(Call::Virtual, "java/time/Duration", "plusMillis", "(J)Ljava/time/Duration;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
l14a = s0a.take();
s0a = l14a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l14a.clone();
s1j = rt.invoke(Call::Virtual, "java/time/Duration", "toMillis", "()J", &[Value::R(s1a.clone())])?.j();
s2a = l14a.clone();
s2j = rt.invoke(Call::Virtual, "java/time/Duration", "toHours", "()J", &[Value::R(s2a.clone())])?.j();
s3a = rt.get_static("java/time/Duration", "ZERO", "Ljava/time/Duration;")?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4j = -1i64;
s5j = 500000000i64;
s4a = rt.invoke(Call::Static, "java/time/Duration", "ofSeconds", "(JJ)Ljava/time/Duration;", &[Value::J(s4j), Value::J(s5j)])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l14a.clone();
s6j = 1i64;
s6a = rt.invoke(Call::Static, "java/time/Duration", "ofHours", "(J)Ljava/time/Duration;", &[Value::J(s6j)])?.r();
s5i = rt.invoke(Call::Virtual, "java/time/Duration", "compareTo", "(Ljava/time/Duration;)I", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.i();
s0a = rt.concat("duration \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'J', Value::J(s1j)), (b'J', Value::J(s2j)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'I', Value::I(s5i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0j = 1765300000123i64;
s0a = rt.invoke(Call::Static, "java/time/Instant", "ofEpochMilli", "(J)Ljava/time/Instant;", &[Value::J(s0j)])?.r();
l15a = s0a.take();
s0a = l15a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l15a.clone();
s2j = 60i64;
s1a = rt.invoke(Call::Virtual, "java/time/Instant", "plusSeconds", "(J)Ljava/time/Instant;", &[Value::R(s1a.clone()), Value::J(s2j)])?.r();
s1j = rt.invoke(Call::Virtual, "java/time/Instant", "toEpochMilli", "()J", &[Value::R(s1a.clone())])?.j();
s2j = 0i64;
s2a = rt.invoke(Call::Static, "java/time/Instant", "ofEpochSecond", "(J)Ljava/time/Instant;", &[Value::J(s2j)])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l15a.clone();
s4a = l15a.clone();
s5j = 1i64;
s4a = rt.invoke(Call::Virtual, "java/time/Instant", "plusMillis", "(J)Ljava/time/Instant;", &[Value::R(s4a.clone()), Value::J(s5j)])?.r();
s3i = rt.invoke(Call::Virtual, "java/time/Instant", "isBefore", "(Ljava/time/Instant;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s0a = rt.concat("instant \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'J', Value::J(s1j)), (b'L', Value::R(s2a.clone())), (b'Z', Value::I(s3i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0j = 1765300000i64;
s1i = 0i32;
s2a = rt.get_static("java/time/ZoneOffset", "UTC", "Ljava/time/ZoneOffset;")?.r();
s0a = rt.invoke(Call::Static, "java/time/LocalDateTime", "ofEpochSecond", "(JILjava/time/ZoneOffset;)Ljava/time/LocalDateTime;", &[Value::J(s0j), Value::I(s1i), Value::R(s2a.clone())])?.r();
l16a = s0a.take();
s0a = l16a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l16a.clone();
s2a = Some(rt.intern("yyyy/MM/dd HH:mm:ss EEE MMM a"));
s2a = rt.invoke(Call::Static, "java/time/format/DateTimeFormatter", "ofPattern", "(Ljava/lang/String;)Ljava/time/format/DateTimeFormatter;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/time/LocalDateTime", "format", "(Ljava/time/format/DateTimeFormatter;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l16a.clone();
s2i = rt.invoke(Call::Virtual, "java/time/LocalDateTime", "getDayOfMonth", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.concat("local \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(Obj::class("conf/Conformance$Counter"));
s1a = Some(rt.intern("value"));
s0a = rt.invoke(Call::Static, "java/util/concurrent/atomic/AtomicIntegerFieldUpdater", "newUpdater", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/util/concurrent/atomic/AtomicIntegerFieldUpdater;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l17a = s0a.take();
s0a = rt.new_object("conf/Conformance$Counter")?;
s1a = s0a.clone(); 
rt.enter(crate::m4_conformance::c14::m0, &[Value::R(s1a.clone())])?;
l18a = s0a.take();
s0a = l17a.clone();
s1a = l18a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicIntegerFieldUpdater", "incrementAndGet", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = l17a.clone();
s2a = l18a.clone();
s3i = 5i32;
s1i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicIntegerFieldUpdater", "getAndAdd", "(Ljava/lang/Object;I)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l17a.clone();
s3a = l18a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicIntegerFieldUpdater", "get", "(Ljava/lang/Object;)I", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
s3a = l17a.clone();
s4a = l18a.clone();
s5i = 6i32;
s6i = 10i32;
s3i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicIntegerFieldUpdater", "compareAndSet", "(Ljava/lang/Object;II)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?.i();
s4a = l18a.clone();
s4i = rt.get_field("conf/Conformance$Counter", "value", "I", &s4a)?.i();
s5a = Some(rt.intern("con"));
s6a = Some(rt.intern("cat"));
s5a = rt.invoke(Call::Virtual, "java/lang/String", "concat", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s0a = rt.concat("updater \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'I', Value::I(s4i)), (b'L', Value::R(s5a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("conf/Conformance$Invoker", "register", "(Ljava/lang/String;Ljava/lang/Object;)V", Target::Mod { code: crate::m4_conformance::c32::m38, descriptor: "(Ljava/lang/String;Ljava/lang/String;)V", is_static: true }, vec![]);
l19a = s0a.take();
s0a = l19a.clone();
s1a = Some(rt.intern("first"));
rt.invoke(Call::Interface, "conf/Conformance$Invoker", "register", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l19a.clone();
s1a = Some(rt.intern("LATE"));
s2a = Some(rt.intern("second"));
rt.invoke(Call::Interface, "conf/Conformance$Invoker", "register", "(Ljava/lang/String;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l19a.clone();
s0a = rt.invoke(Call::Interface, "conf/Conformance$Invoker", "describe", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 2i32;
s0a = rt.new_array(b'C', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 97i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 98i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1i = 4i32;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([CI)[C", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l20a = s0a.take();
s0a = l20a.clone();
s1i = 3i32;
s2i = 122i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = 5i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
l21a = s0a.take();
s0a = l20a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l20a.clone();
s2i = 2i32;
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l20a.clone();
s3i = 3i32;
s2i = rt.array_load(&s2a, s3i)?.i();
s3a = l21a.clone();
s4i = 1i32;
s5i = 7i32;
s3a = rt.invoke(Call::Static, "java/util/Arrays", "copyOfRange", "([III)[I", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.r();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([I)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4i = 2i32;
s4a = rt.new_array(b'I', s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7i = 1i32;
rt.array_store(&s5a, s6i, Value::I(s7i))?;
s5a = s4a.clone(); 
s6i = 1i32;
s7i = 2i32;
rt.array_store(&s5a, s6i, Value::I(s7i))?;
s5i = 2i32;
s5a = rt.new_array(b'I', s5i)?;
s6a = s5a.clone(); 
s7i = 0i32;
s8i = 1i32;
rt.array_store(&s6a, s7i, Value::I(s8i))?;
s6a = s5a.clone(); 
s7i = 1i32;
s8i = 2i32;
rt.array_store(&s6a, s7i, Value::I(s8i))?;
s4i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([I[I)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s5a = l21a.clone();
s6i = 7i32;
s5i = rt.invoke(Call::Static, "java/util/Arrays", "binarySearch", "([II)I", &[Value::R(s5a.clone()), Value::I(s6i)])?.i();
s6a = l21a.clone();
s7i = 4i32;
s6i = rt.invoke(Call::Static, "java/util/Arrays", "binarySearch", "([II)I", &[Value::R(s6a.clone()), Value::I(s7i)])?.i();
s7i = 2i32;
s7a = rt.new_array(b'I', s7i)?;
s8a = s7a.clone(); 
s9i = 0i32;
s10i = 1i32;
rt.array_store(&s8a, s9i, Value::I(s10i))?;
s8a = s7a.clone(); 
s9i = 1i32;
s10i = 2i32;
rt.array_store(&s8a, s9i, Value::I(s10i))?;
s7i = rt.invoke(Call::Static, "java/util/Arrays", "hashCode", "([I)I", &[Value::R(s7a.clone())])?.i();
s8i = 1i32;
s8a = rt.new_ref_array("java/lang/String", s8i)?;
s9a = s8a.clone(); 
s10i = 0i32;
s11a = Some(rt.intern("q"));
rt.array_store(&s9a, s10i, Value::R(s11a.clone()))?;
s9i = 2i32;
s8a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s8a.clone()), Value::I(s9i)])?.r();
s8a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s8a.clone())])?.r();
s0a = rt.concat("arrays \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'C', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'Z', Value::I(s4i)), (b'I', Value::I(s5i)), (b'I', Value::I(s6i)), (b'I', Value::I(s7i)), (b'L', Value::R(s8a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("PT1H30M"));
s0a = rt.invoke(Call::Static, "java/time/Duration", "parse", "(Ljava/lang/CharSequence;)Ljava/time/Duration;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("P2DT3.5S"));
s1a = rt.invoke(Call::Static, "java/time/Duration", "parse", "(Ljava/lang/CharSequence;)Ljava/time/Duration;", &[Value::R(s1a.clone())])?.r();
s1j = rt.invoke(Call::Virtual, "java/time/Duration", "toMillis", "()J", &[Value::R(s1a.clone())])?.j();
s2a = Some(rt.intern("-PT6H3M"));
s2a = rt.invoke(Call::Static, "java/time/Duration", "parse", "(Ljava/lang/CharSequence;)Ljava/time/Duration;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("duration parse \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'J', Value::J(s1j)), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Boolean", name: "parseBoolean", descriptor: "(Ljava/lang/String;)Z" }, vec![]);
l22a = s0a.take();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m37, descriptor: "(Ljava/lang/String;)Ljava/lang/Character;", is_static: true }, vec![]);
l23a = s0a.take();
s0a = l22a.clone();
s1a = Some(rt.intern("true"));
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l24a = s0a.take();
s0a = l23a.clone();
s1a = Some(rt.intern("xyz"));
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l25a = s0a.take();
s0a = l24a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l24a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l25a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l25a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = Some(rt.intern("a😀b"));
s4a = rt.invoke(Call::Virtual, "java/lang/String", "codePoints", "()Ljava/util/stream/IntStream;", &[Value::R(s4a.clone())])?.r();
s4j = rt.invoke(Call::Interface, "java/util/stream/IntStream", "count", "()J", &[Value::R(s4a.clone())])?.j();
s0a = rt.concat("boxing lambdas \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'J', Value::J(s4j))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("abcabcabc"));
l26a = s0a.take();
s0a = l26a.clone();
s1i = 99i32;
s2i = 3i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
s1a = l26a.clone();
s2a = Some(rt.intern("bc"));
s3i = 5i32;
s1i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l26a.clone();
s3i = 97i32;
s4i = 5i32;
s2i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(II)I", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?.i();
s3a = l26a.clone();
s4a = Some(rt.intern("abc"));
s5i = 4i32;
s3i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(Ljava/lang/String;I)I", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?.i();
s4a = l26a.clone();
s5i = 122i32;
s4i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(I)I", &[Value::R(s4a.clone()), Value::I(s5i)])?.i();
s5a = l26a.clone();
s6a = Some(rt.intern(""));
s7i = 20i32;
s5i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;I)I", &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::I(s7i)])?.i();
s6a = l26a.clone();
s7a = Some(rt.intern("c"));
s8i = -1i32;
s6i = rt.invoke(Call::Virtual, "java/lang/String", "lastIndexOf", "(Ljava/lang/String;I)I", &[Value::R(s6a.clone()), Value::R(s7a.clone()), Value::I(s8i)])?.i();
s0a = rt.concat("indexes \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i)), (b'I', Value::I(s4i)), (b'I', Value::I(s5i)), (b'I', Value::I(s6i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("boom"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Static, "java/util/concurrent/CompletableFuture", "failedFuture", "(Ljava/lang/Throwable;)Ljava/util/concurrent/CompletableFuture;", &[Value::R(s0a.clone())])?.r();
l27a = s0a.take();
s0a = l27a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "isCompletedExceptionally", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = l27a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m36, descriptor: "(Ljava/lang/Throwable;)Ljava/lang/String;", is_static: true }, vec![]);
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "exceptionally", "(Ljava/util/function/Function;)Ljava/util/concurrent/CompletableFuture;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "join", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l27a.clone();
s3a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m35, descriptor: "(Ljava/lang/String;Ljava/lang/Throwable;)Ljava/lang/String;", is_static: true }, vec![]);
s2a = rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "handle", "(Ljava/util/function/BiFunction;)Ljava/util/concurrent/CompletableFuture;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "join", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s0a = rt.concat("failed future \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l27a.clone();
s0a = match rt.invoke(Call::Virtual, "java/util/concurrent/CompletableFuture", "join", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } }.r();
pc = 2168; continue 'run;
}
2150 => {
l28a = s0a.take();
s0a = l28a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/concurrent/CompletionException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Throwable", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("join threw \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 2168; continue 'run;
}
2168 => {
s0a = rt.new_object("java/util/Properties")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/Properties", "<init>", "()V", &[Value::R(s1a.clone())])?;
l28a = s0a.take();
s0a = l28a.clone();
s1a = Some(rt.intern("k"));
s2a = Some(rt.intern("v"));
s0a = rt.invoke(Call::Virtual, "java/util/Properties", "setProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l28a.clone();
s1a = Some(rt.intern("n"));
s2a = Some(rt.intern("1"));
s0a = rt.invoke(Call::Virtual, "java/util/Properties", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l28a.clone();
s1a = Some(rt.intern("k"));
s0a = rt.invoke(Call::Virtual, "java/util/Properties", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l28a.clone();
s2a = Some(rt.intern("missing"));
s3a = Some(rt.intern("d"));
s1a = rt.invoke(Call::Virtual, "java/util/Properties", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = l28a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/Properties", "size", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.concat("props \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/regex/PatternSyntaxException") { s0a = Some(thrown.0); pc = 482; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 910; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 925; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 988; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 1003; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741830 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 1061; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741831 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 1071; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741832 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1136; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1216; continue 'run; } return Err(thrown); }
1073741833 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 1413; continue 'run; } return Err(thrown); }
1073741834 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/util/concurrent/CompletionException") { s0a = Some(thrown.0); pc = 2150; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s10a: Ref = None;
let mut s10i: i32 = 0i32;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
let mut s8i: i32 = 0i32;
let mut s9a: Ref = None;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0i = 18i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("zebra"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("apple"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("mango"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = Some(rt.intern("kiwi"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = Some(rt.intern("banana"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = Some(rt.intern("cherry"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = Some(rt.intern("date"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = Some(rt.intern("fig"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3a = Some(rt.intern("grape"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3a = Some(rt.intern("lemon"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3a = Some(rt.intern("lime"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3a = Some(rt.intern("melon"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3a = Some(rt.intern("nut"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3a = Some(rt.intern("olive"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3a = Some(rt.intern("pear"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3a = Some(rt.intern("plum"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3a = Some(rt.intern("quince"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 17i32;
s3a = Some(rt.intern("rasp"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 136; continue 'run;
}
136 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 169; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s2a = l4a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 136; continue 'run;
}
169 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("hash map \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("hash keys \u{1} values \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
s2i = 100i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 3i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 17i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s5i = 64i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
s6i = 1i32;
s6a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s6i)])?.r();
s7i = 33i32;
s7a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s7i)])?.r();
s8i = 1000i32;
s8a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s8i)])?.r();
s9i = -5i32;
s9a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s9i)])?.r();
s10i = 16i32;
s10a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s10i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?.r();
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = rt.new_object("java/util/ArrayList")?;
s3a = s2a.clone(); 
s4a = l1a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("hash set \u{1} first \u{1} list \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 4i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("delta"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("alpha"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("charlie"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = Some(rt.intern("bravo"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/stream/Stream", "of", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/stream/Collectors", "toSet", "()Ljava/util/stream/Collector;", &[])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Set")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1i = 4i32;
s1a = rt.new_ref_array("java/lang/String", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(rt.intern("x"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(rt.intern("yy"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 2i32;
s4a = Some(rt.intern("zzz"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 3i32;
s4a = Some(rt.intern("w"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s1a = rt.invoke(Call::Static, "java/util/stream/Stream", "of", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/String", name: "length", descriptor: "()I" }, vec![]);
s2a = rt.invoke(Call::Static, "java/util/stream/Collectors", "groupingBy", "(Ljava/util/function/Function;)Ljava/util/stream/Collector;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("collected \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/TreeMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/util/TreeMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/TreeMap", "firstKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/TreeMap", "lastKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l3a.clone();
s3a = Some(rt.intern("m"));
s2a = rt.invoke(Call::Virtual, "java/util/TreeMap", "ceilingKey", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s3a = l3a.clone();
s4a = Some(rt.intern("m"));
s3a = rt.invoke(Call::Virtual, "java/util/TreeMap", "floorKey", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/String")?;
s4a = l3a.clone();
s5a = Some(rt.intern("lime"));
s4a = rt.invoke(Call::Virtual, "java/util/TreeMap", "higherKey", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/String")?;
s5a = l3a.clone();
s6a = Some(rt.intern("cherry"));
s5a = rt.invoke(Call::Virtual, "java/util/TreeMap", "headMap", "(Ljava/lang/Object;)Ljava/util/SortedMap;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6a = l3a.clone();
s7a = Some(rt.intern("rasp"));
s8i = 1i32;
s6a = rt.invoke(Call::Virtual, "java/util/TreeMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s6a.clone()), Value::R(s7a.clone()), Value::I(s8i)])?.r();
s6a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
s7a = l3a.clone();
s8a = Some(rt.intern("kiwi"));
s9a = Some(rt.intern("mango"));
s7a = rt.invoke(Call::Virtual, "java/util/TreeMap", "subMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;", &[Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?.r();
s7a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s7a.clone())])?.r();
s0a = rt.concat("tree \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'L', Value::R(s7a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/TreeSet")?;
s1a = s0a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Comparator", "reverseOrder", "()Ljava/util/Comparator;", &[])?.r();
rt.invoke(Call::Special, "java/util/TreeSet", "<init>", "(Ljava/util/Comparator;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/TreeSet", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l4a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/TreeSet", "first", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s3i = 50i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/util/TreeSet", "ceiling", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l4a.clone();
s4i = 17i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s3a = rt.invoke(Call::Virtual, "java/util/TreeSet", "headSet", "(Ljava/lang/Object;)Ljava/util/SortedSet;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l4a.clone();
s4a = rt.invoke(Call::Virtual, "java/util/TreeSet", "pollLast", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l4a.clone();
s5a = rt.invoke(Call::Virtual, "java/util/TreeSet", "descendingSet", "()Ljava/util/NavigableSet;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s0a = rt.concat("tree set \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m4_conformance::c32::m34, descriptor: "(Ljava/lang/String;)Z", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "java/util/Set", "removeIf", "(Ljava/util/function/Predicate;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
s4a = l0a.clone();
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s1i = rt.invoke(Call::Interface, "java/util/Map", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Map", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s3a = rt.new_object("java/util/TreeMap")?;
s4a = s3a.clone(); 
s5a = l0a.clone();
rt.invoke(Call::Special, "java/util/TreeMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s3i = rt.invoke(Call::Virtual, "java/util/TreeMap", "hashCode", "()I", &[Value::R(s3a.clone())])?.i();
if s2i != s3i { pc = 649; continue 'run; }
pc = 645; continue 'run;
}
645 => {
s2i = 1i32;
pc = 650; continue 'run;
}
649 => {
s2i = 0i32;
pc = 650; continue 'run;
}
650 => {
s3i = 1i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 2i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s3a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4i = 2i32;
s4a = rt.new_ref_array("java/lang/Integer", s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7i = 1i32;
s7a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s7i)])?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 1i32;
s7i = 2i32;
s7a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s7i)])?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s4a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s4a.clone())])?.r();
s3i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4i = 1i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s5i = 2i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
s4a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s4a.clone())])?.i();
s0a = rt.concat("linked copy \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'I', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/Comparator", "reverseOrder", "()Ljava/util/Comparator;", &[])?.r();
s1a = rt.invoke(Call::Static, "java/util/Map$Entry", "comparingByValue", "(Ljava/util/Comparator;)Ljava/util/Comparator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "sorted", "(Ljava/util/Comparator;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1j = 3i64;
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "limit", "(J)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/util/Map$Entry", name: "getKey", descriptor: "()Ljava/lang/Object;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "toList", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/Set", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Map$Entry", "comparingByKey", "()Ljava/util/Comparator;", &[])?.r();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream", "min", "(Ljava/util/Comparator;)Ljava/util/Optional;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("entries \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("OfflinePlayer:Alex"));
s1a = rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;")?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "getBytes", "(Ljava/nio/charset/Charset;)[B", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/UUID", "nameUUIDFromBytes", "([B)Ljava/util/UUID;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = rt.new_object("java/util/UUID")?;
s1a = s0a.clone(); 
s2j = -1i64;
s3j = 5i64;
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
l7a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l6a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/UUID", "version", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l6a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/UUID", "variant", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l7a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l7a.clone();
s4j = rt.invoke(Call::Virtual, "java/util/UUID", "getMostSignificantBits", "()J", &[Value::R(s4a.clone())])?.j();
s5a = l7a.clone();
s6a = l6a.clone();
s5i = rt.invoke(Call::Virtual, "java/util/UUID", "compareTo", "(Ljava/util/UUID;)I", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.i();
s6a = l6a.clone();
s7a = l7a.clone();
s6i = rt.invoke(Call::Virtual, "java/util/UUID", "compareTo", "(Ljava/util/UUID;)I", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?.i();
s7a = l7a.clone();
s7i = rt.invoke(Call::Virtual, "java/util/UUID", "hashCode", "()I", &[Value::R(s7a.clone())])?.i();
s0a = rt.concat("uuid \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'J', Value::J(s4j)), (b'I', Value::I(s5i)), (b'I', Value::I(s6i)), (b'I', Value::I(s7i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/math/BigDecimal")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("12.3400"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l8a = s0a.take();
s0a = rt.new_object("java/math/BigInteger")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("123456789012345678901234567890"));
rt.invoke(Call::Special, "java/math/BigInteger", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l9a = s0a.take();
s0a = l8a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l8a.clone();
s1i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "scale", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l8a.clone();
s2a = rt.invoke(Call::Virtual, "java/math/BigDecimal", "stripTrailingZeros", "()Ljava/math/BigDecimal;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l8a.clone();
s4a = rt.new_object("java/math/BigDecimal")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("0.0066"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s3a = rt.invoke(Call::Virtual, "java/math/BigDecimal", "add", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l8a.clone();
s5a = rt.get_static("java/math/BigDecimal", "TEN", "Ljava/math/BigDecimal;")?.r();
s4a = rt.invoke(Call::Virtual, "java/math/BigDecimal", "multiply", "(Ljava/math/BigDecimal;)Ljava/math/BigDecimal;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l8a.clone();
s6i = 1i32;
s7a = rt.get_static("java/math/RoundingMode", "HALF_EVEN", "Ljava/math/RoundingMode;")?.r();
s5a = rt.invoke(Call::Virtual, "java/math/BigDecimal", "setScale", "(ILjava/math/RoundingMode;)Ljava/math/BigDecimal;", &[Value::R(s5a.clone()), Value::I(s6i), Value::R(s7a.clone())])?.r();
s5a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6a = rt.new_object("java/math/BigDecimal")?;
s7a = s6a.clone(); 
s8a = Some(rt.intern("1E-9"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s7a.clone()), Value::R(s8a.clone())])?;
s6a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
s7a = rt.new_object("java/math/BigDecimal")?;
s8a = s7a.clone(); 
s9a = Some(rt.intern("123E+3"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s8a.clone()), Value::R(s9a.clone())])?;
s7a = rt.invoke(Call::Virtual, "java/math/BigDecimal", "toPlainString", "()Ljava/lang/String;", &[Value::R(s7a.clone())])?.r();
s8a = l8a.clone();
s8i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "hashCode", "()I", &[Value::R(s8a.clone())])?.i();
s9a = l8a.clone();
s10a = rt.new_object("java/math/BigDecimal")?;
s11a = s10a.clone(); 
s12a = Some(rt.intern("12.34"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s11a.clone()), Value::R(s12a.clone())])?;
s9i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s9a.clone()), Value::R(s10a.clone())])?.i();
s10a = l8a.clone();
s11a = rt.new_object("java/math/BigDecimal")?;
s12a = s11a.clone(); 
s13a = Some(rt.intern("12.34"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s12a.clone()), Value::R(s13a.clone())])?;
s10i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "compareTo", "(Ljava/math/BigDecimal;)I", &[Value::R(s10a.clone()), Value::R(s11a.clone())])?.i();
s0a = rt.concat("big \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'L', Value::R(s7a.clone())), (b'I', Value::I(s8i)), (b'Z', Value::I(s9i)), (b'I', Value::I(s10i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l9a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l9a.clone();
s2a = rt.get_static("java/math/BigInteger", "ONE", "Ljava/math/BigInteger;")?.r();
s1a = rt.invoke(Call::Virtual, "java/math/BigInteger", "add", "(Ljava/math/BigInteger;)Ljava/math/BigInteger;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l9a.clone();
s2i = rt.invoke(Call::Virtual, "java/math/BigInteger", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l9a.clone();
s4i = 16i32;
s3a = rt.invoke(Call::Virtual, "java/math/BigInteger", "toString", "(I)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::I(s4i)])?.r();
s4a = l9a.clone();
s4a = rt.invoke(Call::Virtual, "java/math/BigInteger", "negate", "()Ljava/math/BigInteger;", &[Value::R(s4a.clone())])?.r();
s4i = rt.invoke(Call::Virtual, "java/math/BigInteger", "bitLength", "()I", &[Value::R(s4a.clone())])?.i();
s5j = -255i64;
s5a = rt.invoke(Call::Static, "java/math/BigInteger", "valueOf", "(J)Ljava/math/BigInteger;", &[Value::J(s5j)])?.r();
s6i = 2i32;
s5a = rt.invoke(Call::Virtual, "java/math/BigInteger", "toString", "(I)Ljava/lang/String;", &[Value::R(s5a.clone()), Value::I(s6i)])?.r();
s6a = rt.new_object("java/math/BigDecimal")?;
s7a = s6a.clone(); 
s8a = Some(rt.intern("42"));
rt.invoke(Call::Special, "java/math/BigDecimal", "<init>", "(Ljava/lang/String;)V", &[Value::R(s7a.clone()), Value::R(s8a.clone())])?;
s6i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "intValueExact", "()I", &[Value::R(s6a.clone())])?.i();
s0a = rt.concat("big int \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'I', Value::I(s4i)), (b'L', Value::R(s5a.clone())), (b'I', Value::I(s6i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 5i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = -3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
l10a = s0a.take();
s0a = l10a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([I)V", &[Value::R(s0a.clone())])?;
s0i = 5i32;
s0a = rt.new_array(b'D', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3d = f64::from_bits(0x3fe0000000000000);
rt.array_store(&s1a, s2i, Value::D(s3d))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3d = f64::from_bits(0x8000000000000000);
rt.array_store(&s1a, s2i, Value::D(s3d))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3d = f64::from_bits(0x0);
rt.array_store(&s1a, s2i, Value::D(s3d))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3d = f64::from_bits(0x7ff8000000000000);
rt.array_store(&s1a, s2i, Value::D(s3d))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3d = f64::from_bits(0xc01d000000000000);
rt.array_store(&s1a, s2i, Value::D(s3d))?;
l11a = s0a.take();
s0a = l11a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([D)V", &[Value::R(s0a.clone())])?;
s0i = 4i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(rt.intern("pear"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(rt.intern("Apple"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = Some(rt.intern("fig"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = Some(rt.intern("banana"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l12a = s0a.take();
s0a = l12a.clone();
s1i = 1i32;
s2i = 4i32;
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0i = 3i32;
s0a = rt.new_ref_array("java/lang/Integer", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 3i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 1i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 2i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l13a = s0a.take();
s0a = l13a.clone();
s1a = rt.invoke(Call::Static, "java/util/Comparator", "reverseOrder", "()Ljava/util/Comparator;", &[])?.r();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 2i32;
s0a = rt.new_ref_array("[I", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 2i32;
s3a = rt.new_array(b'I', s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6i = 1i32;
rt.array_store(&s4a, s5i, Value::I(s6i))?;
s4a = s3a.clone(); 
s5i = 1i32;
s6i = 2i32;
rt.array_store(&s4a, s5i, Value::I(s6i))?;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 1i32;
s3a = rt.new_array(b'I', s3i)?;
s4a = s3a.clone(); 
s5i = 0i32;
s6i = 3i32;
rt.array_store(&s4a, s5i, Value::I(s6i))?;
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l14a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([I)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l11a.clone();
s1a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([D)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l12a.clone();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l13a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l14a.clone();
s4a = rt.invoke(Call::Static, "java/util/Arrays", "deepToString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/RuntimeException")?;
s6a = s5a.clone(); 
s7a = rt.new_object("java/lang/IllegalStateException")?;
s8a = s7a.clone(); 
s9a = Some(rt.intern("inner"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s8a.clone()), Value::R(s9a.clone())])?;
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?;
s5a = rt.invoke(Call::Virtual, "java/lang/RuntimeException", "getMessage", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s0a = rt.concat("sorted \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 160i32;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isWhitespace", "(C)Z", &[Value::I(s0i)])?.i();
s1i = 8195i32;
s1i = rt.invoke(Call::Static, "java/lang/Character", "isWhitespace", "(C)Z", &[Value::I(s1i)])?.i();
s2i = 28i32;
s2i = rt.invoke(Call::Static, "java/lang/Character", "isWhitespace", "(C)Z", &[Value::I(s2i)])?.i();
s3i = 233i32;
s3i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(C)C", &[Value::I(s3i)])?.i();
s4i = 223i32;
s4i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(C)C", &[Value::I(s4i)])?.i();
s5i = 56320i32;
s5i = rt.invoke(Call::Static, "java/lang/Character", "isLowSurrogate", "(C)Z", &[Value::I(s5i)])?.i();
s6a = Some(rt.intern("a😀"));
s7i = 1i32;
s6i = rt.invoke(Call::Static, "java/lang/Character", "codePointAt", "(Ljava/lang/CharSequence;I)I", &[Value::R(s6a.clone()), Value::I(s7i)])?.i();
s7i = 36i32;
s7i = rt.invoke(Call::Static, "java/lang/Character", "isJavaIdentifierStart", "(C)Z", &[Value::I(s7i)])?.i();
s8a = Some(rt.intern("straße"));
s8a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s8a.clone())])?.r();
s9i = 122i32;
s9i = rt.invoke(Call::Static, "java/lang/Character", "getNumericValue", "(C)I", &[Value::I(s9i)])?.i();
s0a = rt.concat("chars \u{1}\u{1}\u{1} \u{1}\u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'C', Value::I(s3i)), (b'C', Value::I(s4i)), (b'Z', Value::I(s5i)), (b'I', Value::I(s6i)), (b'Z', Value::I(s7i)), (b'L', Value::R(s8a.clone())), (b'I', Value::I(s9i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0d = f64::from_bits(0x3ff8000000000000);
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Double", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s1f = f32::from_bits(0xc0100000);
s1a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s1f)])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Float", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s2j = -7i64;
s2a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s2j)])?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/Long", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 120i32;
s3a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s3i)])?.r();
s3i = rt.invoke(Call::Virtual, "java/lang/Character", "hashCode", "()I", &[Value::R(s3a.clone())])?.i();
s4i = 300i32;
s4a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s4i)])?.r();
s4i = rt.invoke(Call::Virtual, "java/lang/Short", "hashCode", "()I", &[Value::R(s4a.clone())])?.i();
s0a = rt.concat("boxed hashes \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i)), (b'I', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s10i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
let mut s8i: i32 = 0i32;
let mut s9a: Ref = None;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/BitSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/BitSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "set", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = 5i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "set", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = 64i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "set", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = 70i32;
s2i = 73i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "set", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/BitSet", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/BitSet")?;
l1a = s0a.take();
s0a = l1a.clone();
s1i = 5i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "clear", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 0i32;
s2i = 3i32;
rt.invoke(Call::Virtual, "java/util/BitSet", "flip", "(II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/BitSet", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/BitSet")?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "java/util/BitSet", "and", "(Ljava/util/BitSet;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Virtual, "java/util/BitSet", "cardinality", "()I", &[Value::R(s3a.clone())])?.i();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "java/util/BitSet", "length", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l0a.clone();
s6i = 6i32;
s5i = rt.invoke(Call::Virtual, "java/util/BitSet", "nextSetBit", "(I)I", &[Value::R(s5a.clone()), Value::I(s6i)])?.i();
s6a = l0a.clone();
s7i = 70i32;
s6i = rt.invoke(Call::Virtual, "java/util/BitSet", "nextClearBit", "(I)I", &[Value::R(s6a.clone()), Value::I(s7i)])?.i();
s7a = l0a.clone();
s8a = l1a.clone();
s7i = rt.invoke(Call::Virtual, "java/util/BitSet", "intersects", "(Ljava/util/BitSet;)Z", &[Value::R(s7a.clone()), Value::R(s8a.clone())])?.i();
s8a = l0a.clone();
s9a = l0a.clone();
s9a = rt.invoke(Call::Virtual, "java/util/BitSet", "clone", "()Ljava/lang/Object;", &[Value::R(s9a.clone())])?.r();
s8i = rt.invoke(Call::Virtual, "java/util/BitSet", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s8a.clone()), Value::R(s9a.clone())])?.i();
s9a = l0a.clone();
s9i = rt.invoke(Call::Virtual, "java/util/BitSet", "hashCode", "()I", &[Value::R(s9a.clone())])?.i();
s10a = l0a.clone();
s10a = rt.invoke(Call::Virtual, "java/util/BitSet", "clone", "()Ljava/lang/Object;", &[Value::R(s10a.clone())])?.r();
s10a = rt.check_cast(s10a.take(), "java/util/BitSet")?;
s10i = rt.invoke(Call::Virtual, "java/util/BitSet", "hashCode", "()I", &[Value::R(s10a.clone())])?.i();
if s9i != s10i { pc = 130; continue 'run; }
pc = 126; continue 'run;
}
126 => {
s9i = 1i32;
pc = 131; continue 'run;
}
130 => {
s9i = 0i32;
pc = 131; continue 'run;
}
131 => {
s0a = rt.concat("bits \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i)), (b'I', Value::I(s4i)), (b'I', Value::I(s5i)), (b'I', Value::I(s6i)), (b'Z', Value::I(s7i)), (b'Z', Value::I(s8i)), (b'Z', Value::I(s9i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = rt.new_object("java/lang/Thread")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.make_lambda("java/lang/Runnable", "run", "()V", Target::Mod { code: crate::m4_conformance::c32::m33, descriptor: "(Ljava/lang/StringBuilder;)V", is_static: true }, vec![Value::R(s2a.clone())]);
s3a = Some(rt.intern("worker"));
rt.invoke(Call::Special, "java/lang/Thread", "<init>", "(Ljava/lang/Runnable;Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("conf/Conformance$3")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.enter(crate::m4_conformance::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = l4a.clone();
rt.invoke(Call::Virtual, "java/lang/Thread", "start", "()V", &[Value::R(s0a.clone())])?;
s0a = l4a.clone();
rt.invoke(Call::Virtual, "java/lang/Thread", "join", "()V", &[Value::R(s0a.clone())])?;
s0a = l5a.clone();
rt.invoke(Call::Virtual, "java/lang/Thread", "start", "()V", &[Value::R(s0a.clone())])?;
s0a = l5a.clone();
rt.invoke(Call::Virtual, "java/lang/Thread", "join", "()V", &[Value::R(s0a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Thread", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/Thread", "isAlive", "()Z", &[Value::R(s2a.clone())])?.i();
s0a = rt.concat("threads \u{1}\u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'Z', Value::I(s2i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l14i: i32 = 0i32;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l19a: Ref = None;
let mut l1a: Ref = None;
let mut l20a: Ref = None;
let mut l21a: Ref = None;
let mut l22a: Ref = None;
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
let mut s10a: Ref = None;
let mut s10i: i32 = 0i32;
let mut s11a: Ref = None;
let mut s11i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6f: f32 = 0f32;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/ByteArrayOutputStream")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = rt.new_object("java/io/DataOutputStream")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/io/DataOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeBoolean", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = -2i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = -300i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeShort", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 90i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeChar", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 123456789i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1j = -9876543210i64;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeLong", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = l1a.clone();
s1f = f32::from_bits(0x3fc00000);
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0a = l1a.clone();
s1d = f64::from_bits(0xbfb999999999999a);
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeDouble", "(D)V", &[Value::R(s0a.clone()), Value::D(s1d)])?;
s0a = l1a.clone();
s1a = Some(rt.intern("héllo\0€"));
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern("AB"));
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeBytes", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "flush", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/io/DataOutputStream", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s3i = 12i32;
s2a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([BI)[B", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([B)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("data out \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/io/DataInputStream")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/BufferedInputStream")?;
s3a = s2a.clone(); 
s4a = rt.new_object("java/io/ByteArrayInputStream")?;
s5a = s4a.clone(); 
s6a = l2a.clone();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.invoke(Call::Special, "java/io/BufferedInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.invoke(Call::Special, "java/io/DataInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readBoolean", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readByte", "()B", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s2i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readShort", "()S", &[Value::R(s2a.clone())])?.i();
s3a = l3a.clone();
s3i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readChar", "()C", &[Value::R(s3a.clone())])?.i();
s4a = l3a.clone();
s4i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readInt", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l3a.clone();
s5j = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readLong", "()J", &[Value::R(s5a.clone())])?.j();
s6a = l3a.clone();
s6f = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readFloat", "()F", &[Value::R(s6a.clone())])?.f();
s7a = l3a.clone();
s7d = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readDouble", "()D", &[Value::R(s7a.clone())])?.d();
s8a = l3a.clone();
s8a = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readUTF", "()Ljava/lang/String;", &[Value::R(s8a.clone())])?.r();
s9i = 0i32;
s10i = 48i32;
s8a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(CC)Ljava/lang/String;", &[Value::R(s8a.clone()), Value::I(s9i), Value::I(s10i)])?.r();
s9a = l3a.clone();
s9i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "readUnsignedByte", "()I", &[Value::R(s9a.clone())])?.i();
s10a = l3a.clone();
s10i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "read", "()I", &[Value::R(s10a.clone())])?.i();
s11a = l3a.clone();
s11i = rt.invoke(Call::Virtual, "java/io/DataInputStream", "read", "()I", &[Value::R(s11a.clone())])?.i();
s0a = rt.concat("data in \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'B', Value::I(s1i)), (b'S', Value::I(s2i)), (b'C', Value::I(s3i)), (b'I', Value::I(s4i)), (b'J', Value::J(s5j)), (b'F', Value::F(s6f)), (b'D', Value::D(s7d)), (b'L', Value::R(s8a.clone())), (b'I', Value::I(s9i)), (b'I', Value::I(s10i)), (b'I', Value::I(s11i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l3a.clone();
s0i = match rt.invoke(Call::Virtual, "java/io/DataInputStream", "readInt", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s0a = Some(rt.intern("no eof"));
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 229; continue 'run;
}
214 => {
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/EOFException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("eof \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 229; continue 'run;
}
229 => {
s0a = rt.new_object("java/io/ByteArrayOutputStream")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0a = rt.new_object("java/util/zip/GZIPOutputStream")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.invoke(Call::Special, "java/util/zip/GZIPOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = Some(rt.intern("compress me compress me compress me"));
s2a = match rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "java/lang/String", "getBytes", "(Ljava/nio/charset/Charset;)[B", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/util/zip/GZIPOutputStream", "write", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l5a.clone();
rt.invoke(Call::Virtual, "java/util/zip/GZIPOutputStream", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 293; continue 'run;
}
271 => {
l6a = s0a.take();
s0a = l5a.clone();
match rt.invoke(Call::Virtual, "java/util/zip/GZIPOutputStream", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 290; continue 'run;
}
281 => {
l7a = s0a.take();
s0a = l6a.clone();
s1a = l7a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 290; continue 'run;
}
290 => {
s0a = l6a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
293 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/util/zip/GZIPInputStream")?;
s3a = s2a.clone(); 
s4a = rt.new_object("java/io/ByteArrayInputStream")?;
s5a = s4a.clone(); 
s6a = l5a.clone();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
rt.invoke(Call::Special, "java/util/zip/GZIPInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s2a = rt.invoke(Call::Virtual, "java/util/zip/GZIPInputStream", "readAllBytes", "()[B", &[Value::R(s2a.clone())])?.r();
s3a = rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;")?.r();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([BLjava/nio/charset/Charset;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l6a = s0a.take();
s0a = rt.new_object("java/io/ByteArrayOutputStream")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s1a.clone())])?;
l7a = s0a.take();
s0a = rt.new_object("java/util/zip/DeflaterOutputStream")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
rt.invoke(Call::Special, "java/util/zip/DeflaterOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l8a = s0a.take();
s0a = l8a.clone();
s1i = 200i32;
s1a = match rt.new_array(b'B', s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
match rt.invoke(Call::Virtual, "java/util/zip/DeflaterOutputStream", "write", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
s0a = l8a.clone();
rt.invoke(Call::Virtual, "java/util/zip/DeflaterOutputStream", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 391; continue 'run;
}
369 => {
l9a = s0a.take();
s0a = l8a.clone();
match rt.invoke(Call::Virtual, "java/util/zip/DeflaterOutputStream", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
pc = 388; continue 'run;
}
379 => {
l10a = s0a.take();
s0a = l9a.clone();
s1a = l10a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 388; continue 'run;
}
388 => {
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
391 => {
s0a = rt.new_object("java/util/zip/InflaterInputStream")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/ByteArrayInputStream")?;
s3a = s2a.clone(); 
s4a = l7a.clone();
s4a = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.invoke(Call::Special, "java/util/zip/InflaterInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "java/util/zip/InflaterInputStream", "readAllBytes", "()[B", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l5a.clone();
s1i = 0i32;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 255i32;
s0i = s0i & s1i;
s1a = l5a.clone();
s2i = 1i32;
s1i = rt.array_load(&s1a, s2i)?.i();
s2i = 255i32;
s1i = s1i & s2i;
s2a = l6a.clone();
s3a = l8a.clone();
s3i = rt.array_length(&s3a)?;
s4a = l7a.clone();
s4a = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s4a.clone())])?.r();
s5i = 0i32;
s4i = rt.array_load(&s4a, s5i)?.i();
s5i = 255i32;
s4i = s4i & s5i;
s0a = rt.concat("zip \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i)), (b'I', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("conf/Conformance$Counting")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/ByteArrayInputStream")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("line one\nline two\n"));
s4a = rt.invoke(Call::Virtual, "java/lang/String", "getBytes", "()[B", &[Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_conformance::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l9a = s0a.take();
s0a = rt.new_object("java/io/BufferedReader")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/InputStreamReader")?;
s3a = s2a.clone(); 
s4a = rt.new_object("java/io/ByteArrayInputStream")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("ünï\ncode"));
s7a = rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;")?.r();
s6a = rt.invoke(Call::Virtual, "java/lang/String", "getBytes", "(Ljava/nio/charset/Charset;)[B", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?.r();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s5a = rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;")?.r();
rt.invoke(Call::Special, "java/io/InputStreamReader", "<init>", "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.invoke(Call::Special, "java/io/BufferedReader", "<init>", "(Ljava/io/Reader;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l10a = s0a.take();
s0a = l9a.clone();
s0i = rt.invoke(Call::Virtual, "conf/Conformance$Counting", "read", "()I", &[Value::R(s0a.clone())])?.i();
l11i = s0i;
s0a = l9a.clone();
s0i = rt.invoke(Call::Virtual, "conf/Conformance$Counting", "read", "()I", &[Value::R(s0a.clone())])?.i();
l12i = s0i;
s0i = 4i32;
s0a = rt.new_array(b'B', s0i)?;
l13a = s0a.take();
s0a = l9a.clone();
s1a = l13a.clone();
s2i = 0i32;
s3i = 4i32;
s0i = rt.invoke(Call::Virtual, "conf/Conformance$Counting", "read", "([BII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
l14i = s0i;
s0i = l11i;
s0i = (s0i as u16) as i32;
s1i = l12i;
s1i = (s1i as u16) as i32;
s2a = l9a.clone();
s2i = rt.get_field("conf/Conformance$Counting", "count", "I", &s2a)?.i();
s3i = l14i;
s4a = rt.new_object("java/lang/String")?;
s5a = s4a.clone(); 
s6a = l13a.clone();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([B)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s5a = l10a.clone();
s5a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s6a = l10a.clone();
s6a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s6a.clone())])?.r();
s7a = rt.new_object("java/lang/String")?;
s8a = s7a.clone(); 
s9a = rt.new_object("conf/Conformance$Countdown")?;
s10a = s9a.clone(); 
rt.enter(crate::m4_conformance::c13::m0, &[Value::R(s10a.clone())])?;
s9a = rt.invoke(Call::Virtual, "conf/Conformance$Countdown", "readAllBytes", "()[B", &[Value::R(s9a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([B)V", &[Value::R(s8a.clone()), Value::R(s9a.clone())])?;
s0a = rt.concat("streams \u{1}\u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'C', Value::I(s0i)), (b'C', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i)), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'L', Value::R(s7a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("conf/Conformance$Hex")?;
s1a = s0a.clone(); 
rt.enter(crate::m4_conformance::c17::m0, &[Value::R(s1a.clone())])?;
l15a = s0a.take();
s0a = rt.new_object("java/io/DataOutputStream")?;
s1a = s0a.clone(); 
s2a = l15a.clone();
rt.invoke(Call::Special, "java/io/DataOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l16a = s0a.take();
s0a = l16a.clone();
s1i = 4660i32;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeShort", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l16a.clone();
s1i = 2i32;
s1a = rt.new_array(b'B', s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4i = 1i32;
rt.array_store(&s2a, s3i, Value::I(s4i))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4i = -1i32;
rt.array_store(&s2a, s3i, Value::I(s4i))?;
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "write", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/io/PrintWriter")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/OutputStreamWriter")?;
s3a = s2a.clone(); 
s4a = rt.new_object("java/io/ByteArrayOutputStream")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/io/ByteArrayOutputStream", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = s4a.clone(); 
l0a = s5a.take();
s5a = rt.get_static("java/nio/charset/StandardCharsets", "UTF_8", "Ljava/nio/charset/Charset;")?.r();
rt.invoke(Call::Special, "java/io/OutputStreamWriter", "<init>", "(Ljava/io/OutputStream;Ljava/nio/charset/Charset;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.invoke(Call::Special, "java/io/PrintWriter", "<init>", "(Ljava/io/Writer;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l17a = s0a.take();
s0a = l17a.clone();
s1a = Some(rt.intern("π=3"));
rt.invoke(Call::Virtual, "java/io/PrintWriter", "print", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l17a.clone();
rt.invoke(Call::Virtual, "java/io/PrintWriter", "flush", "()V", &[Value::R(s0a.clone())])?;
s0a = Some(rt.intern("conf"));
s1a = Some(rt.intern(".bin"));
s2i = 0i32;
s2a = rt.new_ref_array("java/nio/file/attribute/FileAttribute", s2i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Files", "createTempFile", "(Ljava/lang/String;Ljava/lang/String;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l18a = s0a.take();
s0a = l18a.clone();
s1i = 0i32;
s1a = rt.new_ref_array("java/nio/file/OpenOption", s1i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Files", "newOutputStream", "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/OutputStream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l19a = s0a.take();
s0a = l19a.clone();
s1i = 4i32;
s1a = match rt.new_array(b'B', s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
s2a = s1a.clone(); 
s3i = 0i32;
s4i = 0i32;
match rt.array_store(&s2a, s3i, Value::I(s4i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
s2a = s1a.clone(); 
s3i = 1i32;
s4i = 1i32;
match rt.array_store(&s2a, s3i, Value::I(s4i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
s2a = s1a.clone(); 
s3i = 2i32;
s4i = 2i32;
match rt.array_store(&s2a, s3i, Value::I(s4i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
s2a = s1a.clone(); 
s3i = 3i32;
s4i = -56i32;
match rt.array_store(&s2a, s3i, Value::I(s4i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
match rt.invoke(Call::Virtual, "java/io/OutputStream", "write", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
s0a = l19a.clone();
if s0a.is_none() { pc = 775; continue 'run; }
pc = 740; continue 'run;
}
740 => {
s0a = l19a.clone();
rt.invoke(Call::Virtual, "java/io/OutputStream", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 775; continue 'run;
}
748 => {
l20a = s0a.take();
s0a = l19a.clone();
if s0a.is_none() { pc = 772; continue 'run; }
pc = 755; continue 'run;
}
755 => {
s0a = l19a.clone();
match rt.invoke(Call::Virtual, "java/io/OutputStream", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } };
pc = 772; continue 'run;
}
763 => {
l21a = s0a.take();
s0a = l20a.clone();
s1a = l21a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 772; continue 'run;
}
772 => {
s0a = l20a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
775 => {
s0a = rt.new_object("java/io/DataOutputStream")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/FileOutputStream")?;
s3a = s2a.clone(); 
s4a = l18a.clone();
s4a = rt.invoke(Call::Interface, "java/nio/file/Path", "toFile", "()Ljava/io/File;", &[Value::R(s4a.clone())])?.r();
s5i = 1i32;
rt.invoke(Call::Special, "java/io/FileOutputStream", "<init>", "(Ljava/io/File;Z)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i)])?;
rt.invoke(Call::Special, "java/io/DataOutputStream", "<init>", "(Ljava/io/OutputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l19a = s0a.take();
s0a = l19a.clone();
s1i = 7i32;
match rt.invoke(Call::Virtual, "java/io/DataOutputStream", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } };
s0a = l19a.clone();
rt.invoke(Call::Virtual, "java/io/DataOutputStream", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 836; continue 'run;
}
814 => {
l20a = s0a.take();
s0a = l19a.clone();
match rt.invoke(Call::Virtual, "java/io/DataOutputStream", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } };
pc = 833; continue 'run;
}
824 => {
l21a = s0a.take();
s0a = l20a.clone();
s1a = l21a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 833; continue 'run;
}
833 => {
s0a = l20a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
836 => {
s0a = l18a.clone();
s1i = 0i32;
s1a = rt.new_ref_array("java/nio/file/OpenOption", s1i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Files", "newInputStream", "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/InputStream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l20a = s0a.take();
s0a = l20a.clone();
s0a = match rt.invoke(Call::Virtual, "java/io/InputStream", "readAllBytes", "()[B", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
l19a = s0a.take();
s0a = l20a.clone();
if s0a.is_none() { pc = 894; continue 'run; }
pc = 859; continue 'run;
}
859 => {
s0a = l20a.clone();
rt.invoke(Call::Virtual, "java/io/InputStream", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 894; continue 'run;
}
867 => {
l21a = s0a.take();
s0a = l20a.clone();
if s0a.is_none() { pc = 891; continue 'run; }
pc = 874; continue 'run;
}
874 => {
s0a = l20a.clone();
match rt.invoke(Call::Virtual, "java/io/InputStream", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } };
pc = 891; continue 'run;
}
882 => {
l22a = s0a.take();
s0a = l21a.clone();
s1a = l22a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 891; continue 'run;
}
891 => {
s0a = l21a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
894 => {
s0a = rt.new_object("java/io/ByteArrayInputStream")?;
s1a = s0a.clone(); 
s2i = 4i32;
s2a = rt.new_array(b'B', s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5i = 9i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5i = 8i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5i = 7i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
s3a = s2a.clone(); 
s4i = 3i32;
s5i = 6i32;
rt.array_store(&s3a, s4i, Value::I(s5i))?;
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l20a = s0a.take();
s0a = l20a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "read", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l20a.clone();
s1i = 10i32;
rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "mark", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l20a.clone();
s0i = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "read", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l20a.clone();
rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "reset", "()V", &[Value::R(s0a.clone())])?;
s0a = l15a.clone();
s0a = rt.get_field("conf/Conformance$Hex", "into", "Ljava/lang/StringBuilder;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l19a.clone();
s3a = rt.invoke(Call::Static, "java/util/Arrays", "toString", "([B)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l20a.clone();
s4i = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "read", "()I", &[Value::R(s4a.clone())])?.i();
s5a = l20a.clone();
s6j = 5i64;
s5j = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "skip", "(J)J", &[Value::R(s5a.clone()), Value::J(s6j)])?.j();
s6a = l20a.clone();
s6i = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "available", "()I", &[Value::R(s6a.clone())])?.i();
s7a = l20a.clone();
s7i = rt.invoke(Call::Virtual, "java/io/ByteArrayInputStream", "markSupported", "()Z", &[Value::R(s7a.clone())])?.i();
s0a = rt.concat("more streams \u{1}\u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'I', Value::I(s4i)), (b'J', Value::J(s5j)), (b'I', Value::I(s6i)), (b'Z', Value::I(s7i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l18a.clone();
rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/EOFException") { s0a = Some(thrown.0); pc = 214; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 271; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 281; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 369; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 379; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 748; continue 'run; } return Err(thrown); }
1073741830 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 763; continue 'run; } return Err(thrown); }
1073741831 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 814; continue 'run; } return Err(thrown); }
1073741832 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 824; continue 'run; } return Err(thrown); }
1073741833 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 867; continue 'run; } return Err(thrown); }
1073741834 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 882; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l17a: Ref = None;
let mut l18i: i32 = 0i32;
let mut l19i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s10i: i32 = 0i32;
let mut s11a: Ref = None;
let mut s11i: i32 = 0i32;
let mut s11j: i64 = 0i64;
let mut s12i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s7i: i32 = 0i32;
let mut s7j: i64 = 0i64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s8f: f32 = 0f32;
let mut s8i: i32 = 0i32;
let mut s9a: Ref = None;
let mut s9f: f32 = 0f32;
let mut s9i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("a"));
s3a = Some(rt.intern("b"));
s4a = Some(rt.intern("c"));
s5a = Some(rt.intern("d"));
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "()Ljava/util/ListIterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "nextIndex", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/ListIterator", "previousIndex", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/ListIterator", "previous", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s3a = l1a.clone();
s3i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasPrevious", "()Z", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4a = rt.invoke(Call::Interface, "java/util/ListIterator", "previous", "()Ljava/lang/Object;", &[Value::R(s4a.clone())])?.r();
s4a = rt.check_cast(s4a.take(), "java/lang/String")?;
s5a = l1a.clone();
s5i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasPrevious", "()Z", &[Value::R(s5a.clone())])?.i();
s0a = rt.concat("\u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone())), (b'Z', Value::I(s3i)), (b'L', Value::R(s4a.clone())), (b'Z', Value::I(s5i))])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "enumeration", "(Ljava/util/Collection;)Ljava/util/Enumeration;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
pc = 106; continue 'run;
}
106 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Enumeration", "hasMoreElements", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 133; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l4a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Enumeration", "nextElement", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 106; continue 'run;
}
133 => {
s0a = Some(Obj::class("conf/Conformance$Planet"));
s0a = rt.invoke(Call::Static, "java/util/EnumSet", "noneOf", "(Ljava/lang/Class;)Ljava/util/EnumSet;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = rt.get_static("conf/Conformance$Planet", "EARTH", "Lconf/Conformance$Planet;")?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l2a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = Some(Obj::class("conf/Conformance$Planet"));
s2a = rt.invoke(Call::Static, "java/util/EnumSet", "allOf", "(Ljava/lang/Class;)Ljava/util/EnumSet;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = rt.get_static("conf/Conformance$Planet", "VENUS", "Lconf/Conformance$Planet;")?.r();
s4a = rt.invoke(Call::Virtual, "conf/Conformance$Planet", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s4a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.get_static("conf/Conformance$Planet", "VENUS", "Lconf/Conformance$Planet;")?.r();
s5a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s0a = rt.concat("misc iter \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0a = l6a.clone();
s1a = Some(rt.intern("x"));
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
s1a = Some(rt.intern("y"));
s2i = 2i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
s1a = Some(rt.intern("x"));
s2i = 10i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "replace", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l7a = s0a.take();
s0a = l6a.clone();
s1a = Some(rt.intern("z"));
s2i = 5i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "replace", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l8a = s0a.take();
s0a = l6a.clone();
s1a = Some(rt.intern("y"));
s2i = 2i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 20i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
l9i = s0i;
s0a = l6a.clone();
s1a = Some(rt.intern("y"));
s2i = 2i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 30i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "replace", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.i();
l10i = s0i;
s0a = l6a.clone();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m32, descriptor: "(Ljava/lang/String;Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true }, vec![]);
rt.invoke(Call::Interface, "java/util/Map", "replaceAll", "(Ljava/util/function/BiFunction;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = Some(rt.intern("--------"));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toCharArray", "()[C", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = Some(rt.intern("hello"));
s1i = 1i32;
s2i = 4i32;
s3a = l11a.clone();
s4i = 2i32;
rt.invoke(Call::Virtual, "java/lang/String", "getChars", "(II[CI)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?;
s0a = Some(rt.intern(""));
l12a = s0a.take();
s0i = 5i32;
s1i = 3i32;
s0i = match rt.invoke(Call::Static, "java/util/Objects", "checkIndex", "(II)I", &[Value::I(s0i), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 369; continue 'run;
}
360 => {
l13a = s0a.take();
s0a = l13a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/IndexOutOfBoundsException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
pc = 369; continue 'run;
}
369 => {
s0a = l7a.clone();
s1a = l8a.clone();
s2i = l9i;
s3i = l10i;
s4a = l6a.clone();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = rt.new_object("java/lang/String")?;
s6a = s5a.clone(); 
s7a = l11a.clone();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([C)V", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?;
s6a = l12a.clone();
s7i = 1i32;
s8i = 3i32;
s7i = rt.invoke(Call::Static, "java/util/Objects", "checkIndex", "(II)I", &[Value::I(s7i), Value::I(s8i)])?.i();
s0a = rt.concat("misc map \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'I', Value::I(s7i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0i = 1i32;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
s1i = 3i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s2i = 5i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 7i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 9i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
l13a = s0a.take();
s0a = l13a.clone();
s1i = 7i32;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = l13a.clone();
s2i = 4i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s1i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2i = 9i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 5i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 1i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3i = 5i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4a = rt.invoke(Call::Static, "java/util/Comparator", "reverseOrder", "()Ljava/util/Comparator;", &[])?.r();
s2i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s3a = Some(rt.intern("-12"));
s3i = rt.invoke(Call::Static, "java/lang/Byte", "parseByte", "(Ljava/lang/String;)B", &[Value::R(s3a.clone())])?.i();
s4a = Some(rt.intern("7f"));
s5i = 16i32;
s4i = rt.invoke(Call::Static, "java/lang/Short", "parseShort", "(Ljava/lang/String;I)S", &[Value::R(s4a.clone()), Value::I(s5i)])?.i();
s5i = 3i32;
s6i = -2i32;
s5i = rt.invoke(Call::Static, "java/lang/Byte", "compare", "(BB)I", &[Value::I(s5i), Value::I(s6i)])?.i();
s6d = f64::from_bits(0x7ff8000000000000);
s7d = f64::from_bits(0x7ff0000000000000);
s6i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s6d), Value::D(s7d)])?.i();
s7d = f64::from_bits(0x8000000000000000);
s8d = f64::from_bits(0x0);
s7i = rt.invoke(Call::Static, "java/lang/Double", "compare", "(DD)I", &[Value::D(s7d), Value::D(s8d)])?.i();
s8f = f32::from_bits(0x3f800000);
s9f = f32::from_bits(0x40000000);
s8i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s8f), Value::F(s9f)])?.i();
s9a = Some(rt.intern("TRUE"));
s9a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;", &[Value::R(s9a.clone())])?.r();
s10i = -1i32;
s11i = 1i32;
s10i = rt.invoke(Call::Static, "java/lang/Integer", "compareUnsigned", "(II)I", &[Value::I(s10i), Value::I(s11i)])?.i();
s11j = 5i64;
s11a = rt.invoke(Call::Static, "java/lang/Long", "toBinaryString", "(J)Ljava/lang/String;", &[Value::J(s11j)])?.r();
s12i = 1i32;
s12i = rt.invoke(Call::Static, "java/lang/Integer", "reverseBytes", "(I)I", &[Value::I(s12i)])?.i();
s0a = rt.concat("misc search \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'B', Value::I(s3i)), (b'S', Value::I(s4i)), (b'I', Value::I(s5i)), (b'I', Value::I(s6i)), (b'I', Value::I(s7i)), (b'I', Value::I(s8i)), (b'L', Value::R(s9a.clone())), (b'I', Value::I(s10i)), (b'L', Value::R(s11a.clone())), (b'I', Value::I(s12i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("a"));
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l14a = s0a.take();
s0a = l14a.clone();
s1i = 98i32;
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(C)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern("cd"));
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("xefx"));
s2i = 1i32;
s3i = 3i32;
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.new_object("conf/Conformance$Spot")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 2i32;
rt.enter(crate::m4_conformance::c30::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
l15a = s0a.take();
s0a = l15a.clone();
s0a = rt.invoke(Call::Virtual, "conf/Conformance$Spot", "clone", "()Lconf/Conformance$Spot;", &[Value::R(s0a.clone())])?.r();
l16a = s0a.take();
s0a = l16a.clone();
s1i = 5i32;
rt.put_field("conf/Conformance$Spot", "x", &s0a, Value::I(s1i))?;
s0a = rt.new_object("java/util/concurrent/Semaphore")?;
s1a = s0a.clone(); 
s2i = 2i32;
rt.invoke(Call::Special, "java/util/concurrent/Semaphore", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l17a = s0a.take();
s0a = l17a.clone();
s1i = 2i32;
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/Semaphore", "tryAcquire", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l18i = s0i;
s0a = l17a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/Semaphore", "tryAcquire", "()Z", &[Value::R(s0a.clone())])?.i();
l19i = s0i;
s0a = l17a.clone();
rt.invoke(Call::Virtual, "java/util/concurrent/Semaphore", "release", "()V", &[Value::R(s0a.clone())])?;
s0a = l14a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l15a.clone();
s1i = rt.get_field("conf/Conformance$Spot", "x", "I", &s1a)?.i();
s2a = l16a.clone();
s2i = rt.get_field("conf/Conformance$Spot", "x", "I", &s2a)?.i();
s3a = l16a.clone();
s3i = rt.get_field("conf/Conformance$Spot", "y", "I", &s3a)?.i();
s4i = l18i;
s5i = l19i;
s6a = l17a.clone();
s6i = rt.invoke(Call::Virtual, "java/util/concurrent/Semaphore", "availablePermits", "()I", &[Value::R(s6a.clone())])?.i();
s7a = rt.new_object("java/util/concurrent/CountDownLatch")?;
s8a = s7a.clone(); 
s9i = 0i32;
rt.invoke(Call::Special, "java/util/concurrent/CountDownLatch", "<init>", "(I)V", &[Value::R(s8a.clone()), Value::I(s9i)])?;
s7j = rt.invoke(Call::Virtual, "java/util/concurrent/CountDownLatch", "getCount", "()J", &[Value::R(s7a.clone())])?.j();
s0a = rt.concat("misc other \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'I', Value::I(s2i)), (b'I', Value::I(s3i)), (b'Z', Value::I(s4i)), (b'Z', Value::I(s5i)), (b'I', Value::I(s6i)), (b'J', Value::J(s7j))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IndexOutOfBoundsException") { s0a = Some(thrown.0); pc = 360; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s10d: f64 = 0f64;
let mut s10f: f32 = 0f32;
let mut s11f: f32 = 0f32;
let mut s11j: i64 = 0i64;
let mut s12i: i32 = 0i32;
let mut s12j: i64 = 0i64;
let mut s13i: i32 = 0i32;
let mut s13j: i64 = 0i64;
let mut s14i: i32 = 0i32;
let mut s14j: i64 = 0i64;
let mut s15d: f64 = 0f64;
let mut s15i: i32 = 0i32;
let mut s16d: f64 = 0f64;
let mut s17d: f64 = 0f64;
let mut s18d: f64 = 0f64;
let mut s19d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s20d: f64 = 0f64;
let mut s21d: f64 = 0f64;
let mut s22d: f64 = 0f64;
let mut s23d: f64 = 0f64;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4d: f64 = 0f64;
let mut s4f: f32 = 0f32;
let mut s4i: i32 = 0i32;
let mut s5d: f64 = 0f64;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6d: f64 = 0f64;
let mut s6f: f32 = 0f32;
let mut s6j: i64 = 0i64;
let mut s7d: f64 = 0f64;
let mut s8d: f64 = 0f64;
let mut s9d: f64 = 0f64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = f64::from_bits(0x4004000000000000);
s0d = rt.invoke(Call::Static, "java/lang/Math", "rint", "(D)D", &[Value::D(s0d)])?.d();
s1d = f64::from_bits(0xc00c000000000000);
s1d = rt.invoke(Call::Static, "java/lang/Math", "rint", "(D)D", &[Value::D(s1d)])?.d();
s2d = f64::from_bits(0x3fdfffffffffffff);
s2j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s2d)])?.j();
s3d = f64::from_bits(0xc004000000000000);
s3j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s3d)])?.j();
s4f = f32::from_bits(0x40200000);
s4i = rt.invoke(Call::Static, "java/lang/Math", "round", "(F)I", &[Value::F(s4f)])?.i();
s5d = f64::from_bits(0x7ff8000000000000);
s5j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s5d)])?.j();
s6d = f64::from_bits(0x46293e5939a08cea);
s6j = rt.invoke(Call::Static, "java/lang/Math", "round", "(D)J", &[Value::D(s6d)])?.j();
s7d = f64::from_bits(0x7ff8000000000000);
s8d = f64::from_bits(0x3ff0000000000000);
s7d = rt.invoke(Call::Static, "java/lang/Math", "max", "(DD)D", &[Value::D(s7d), Value::D(s8d)])?.d();
s8d = f64::from_bits(0x8000000000000000);
s9d = f64::from_bits(0x0);
s8d = rt.invoke(Call::Static, "java/lang/Math", "max", "(DD)D", &[Value::D(s8d), Value::D(s9d)])?.d();
s9d = f64::from_bits(0x8000000000000000);
s10d = f64::from_bits(0x0);
s9d = rt.invoke(Call::Static, "java/lang/Math", "min", "(DD)D", &[Value::D(s9d), Value::D(s10d)])?.d();
s10f = f32::from_bits(0x3f800000);
s11f = f32::from_bits(0x7fc00000);
s10f = rt.invoke(Call::Static, "java/lang/Math", "min", "(FF)F", &[Value::F(s10f), Value::F(s11f)])?.f();
s11j = -7i64;
s12j = 3i64;
s11j = rt.invoke(Call::Static, "java/lang/Math", "floorMod", "(JJ)J", &[Value::J(s11j), Value::J(s12j)])?.j();
s12j = -7i64;
s13i = 3i32;
s12i = rt.invoke(Call::Static, "java/lang/Math", "floorMod", "(JI)I", &[Value::J(s12j), Value::I(s13i)])?.i();
s13j = -7i64;
s14j = 2i64;
s13j = rt.invoke(Call::Static, "java/lang/Math", "floorDiv", "(JJ)J", &[Value::J(s13j), Value::J(s14j)])?.j();
s14i = 7i32;
s15i = 2i32;
s14i = rt.invoke(Call::Static, "java/lang/Math", "ceilDiv", "(II)I", &[Value::I(s14i), Value::I(s15i)])?.i();
s15d = f64::from_bits(0xc010000000000000);
s15d = rt.invoke(Call::Static, "java/lang/Math", "signum", "(D)D", &[Value::D(s15d)])?.d();
s16d = f64::from_bits(0x8000000000000000);
s16d = rt.invoke(Call::Static, "java/lang/Math", "signum", "(D)D", &[Value::D(s16d)])?.d();
s17d = f64::from_bits(0x4008000000000000);
s18d = f64::from_bits(0x4010000000000000);
s17d = rt.invoke(Call::Static, "java/lang/Math", "hypot", "(DD)D", &[Value::D(s17d), Value::D(s18d)])?.d();
s18d = f64::from_bits(0x403b000000000000);
s18d = rt.invoke(Call::Static, "java/lang/Math", "cbrt", "(D)D", &[Value::D(s18d)])?.d();
s19d = f64::from_bits(0x0);
s19d = rt.invoke(Call::Static, "java/lang/Math", "exp", "(D)D", &[Value::D(s19d)])?.d();
s20d = f64::from_bits(0x3ff0000000000000);
s20d = rt.invoke(Call::Static, "java/lang/Math", "log", "(D)D", &[Value::D(s20d)])?.d();
s21d = f64::from_bits(0x408f400000000000);
s21d = rt.invoke(Call::Static, "java/lang/Math", "log10", "(D)D", &[Value::D(s21d)])?.d();
s22d = f64::from_bits(0x0);
s22d = rt.invoke(Call::Static, "java/lang/Math", "atan", "(D)D", &[Value::D(s22d)])?.d();
s23d = f64::from_bits(0x8000000000000000);
s23d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s23d)])?.d();
s0a = rt.concat("math \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'D', Value::D(s0d)), (b'D', Value::D(s1d)), (b'J', Value::J(s2j)), (b'J', Value::J(s3j)), (b'I', Value::I(s4i)), (b'J', Value::J(s5j)), (b'J', Value::J(s6j)), (b'D', Value::D(s7d)), (b'D', Value::D(s8d)), (b'D', Value::D(s9d)), (b'F', Value::F(s10f)), (b'J', Value::J(s11j)), (b'I', Value::I(s12i)), (b'J', Value::J(s13j)), (b'I', Value::I(s14i)), (b'D', Value::D(s15d)), (b'D', Value::D(s16d)), (b'D', Value::D(s17d)), (b'D', Value::D(s18d)), (b'D', Value::D(s19d)), (b'D', Value::D(s20d)), (b'D', Value::D(s21d)), (b'D', Value::D(s22d)), (b'D', Value::D(s23d))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern(""));
l0a = s0a.take();
s0i = 2147483647i32;
s1i = 1i32;
s0i = match rt.invoke(Call::Static, "java/lang/Math", "addExact", "(II)I", &[Value::I(s0i), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
pc = 186; continue 'run;
}
174 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/ArithmeticException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1}\u{1};", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
l0a = s0a.take();
pc = 186; continue 'run;
}
186 => {
s0j = 9223372036854775807i64;
s1j = 2i64;
s0j = match rt.invoke(Call::Static, "java/lang/Math", "multiplyExact", "(JJ)J", &[Value::J(s0j), Value::J(s1j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.j();
pc = 211; continue 'run;
}
199 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/ArithmeticException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1}\u{1};", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
l0a = s0a.take();
pc = 211; continue 'run;
}
211 => {
s0j = 1099511627776i64;
s0i = match rt.invoke(Call::Static, "java/lang/Math", "toIntExact", "(J)I", &[Value::J(s0j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
pc = 233; continue 'run;
}
221 => {
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/ArithmeticException", "getMessage", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1}\u{1};", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
l0a = s0a.take();
pc = 233; continue 'run;
}
233 => {
s0a = l0a.clone();
s1i = 2i32;
s2i = 3i32;
s1i = rt.invoke(Call::Static, "java/lang/Math", "addExact", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2j = 9223372036854775807i64;
s3j = 4i64;
s2j = rt.invoke(Call::Static, "java/lang/Math", "multiplyHigh", "(JJ)J", &[Value::J(s2j), Value::J(s3j)])?.j();
s3j = 15i64;
s4i = 0i32;
s5i = 10i32;
s3i = rt.invoke(Call::Static, "java/lang/Math", "clamp", "(JII)I", &[Value::J(s3j), Value::I(s4i), Value::I(s5i)])?.i();
s4d = f64::from_bits(0x4008000000000000);
s5d = f64::from_bits(0xbff0000000000000);
s4d = rt.invoke(Call::Static, "java/lang/Math", "copySign", "(DD)D", &[Value::D(s4d), Value::D(s5d)])?.d();
s5d = f64::from_bits(0x3ff0000000000000);
s5d = rt.invoke(Call::Static, "java/lang/Math", "ulp", "(D)D", &[Value::D(s5d)])?.d();
s6f = f32::from_bits(0x3f800000);
s6f = rt.invoke(Call::Static, "java/lang/Math", "nextUp", "(F)F", &[Value::F(s6f)])?.f();
s7d = f64::from_bits(0x400921fb54442d18);
s7d = rt.invoke(Call::Static, "java/lang/Math", "toDegrees", "(D)D", &[Value::D(s7d)])?.d();
s8d = f64::from_bits(0x4066800000000000);
s8d = rt.invoke(Call::Static, "java/lang/Math", "toRadians", "(D)D", &[Value::D(s8d)])?.d();
s0a = rt.concat("math exact \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'J', Value::J(s2j)), (b'I', Value::I(s3i)), (b'D', Value::D(s4d)), (b'D', Value::D(s5d)), (b'F', Value::F(s6f)), (b'D', Value::D(s7d)), (b'D', Value::D(s8d))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArithmeticException") { s0a = Some(thrown.0); pc = 174; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArithmeticException") { s0a = Some(thrown.0); pc = 199; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArithmeticException") { s0a = Some(thrown.0); pc = 221; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
let mut s10a: Ref = None;
let mut s10d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5d: f64 = 0f64;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
let mut s7a: Ref = None;
let mut s7d: f64 = 0f64;
let mut s8a: Ref = None;
let mut s8d: f64 = 0f64;
let mut s9a: Ref = None;
let mut s9d: f64 = 0f64;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/text/DecimalFormat")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("#,##0.00"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l0a = s0a.take();
s0a = rt.new_object("java/text/DecimalFormat")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("0.#"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = rt.new_object("java/text/DecimalFormat")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("0.0%"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1d = f64::from_bits(0x4132d687e4189375);
s0a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s1a = l0a.clone();
s2d = f64::from_bits(0xbf747ae147ae147b);
s1a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::D(s2d)])?.r();
s2a = l0a.clone();
s3d = f64::from_bits(0x3fc0000000000000);
s2a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s3a = l0a.clone();
s4j = 42i64;
s3a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(J)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::J(s4j)])?.r();
s4a = l1a.clone();
s5d = f64::from_bits(0x4002000000000000);
s4a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s4a.clone()), Value::D(s5d)])?.r();
s5a = l1a.clone();
s6d = f64::from_bits(0x4002cccccccccccd);
s5a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s5a.clone()), Value::D(s6d)])?.r();
s6a = l1a.clone();
s7d = f64::from_bits(0x401c000000000000);
s6a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s6a.clone()), Value::D(s7d)])?.r();
s7a = l2a.clone();
s8d = f64::from_bits(0x3fbf9a6b50b0f27c);
s7a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s7a.clone()), Value::D(s8d)])?.r();
s8a = l1a.clone();
s9d = f64::from_bits(0x3e7ad7f29abcaf48);
s8a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s8a.clone()), Value::D(s9d)])?.r();
s9a = l0a.clone();
s10d = f64::from_bits(0x41cdcd6500000000);
s9a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s9a.clone()), Value::D(s10d)])?.r();
s0a = rt.concat("decimal \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'L', Value::R(s7a.clone())), (b'L', Value::R(s8a.clone())), (b'L', Value::R(s9a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Static, "java/text/NumberFormat", "getInstance", "(Ljava/util/Locale;)Ljava/text/NumberFormat;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1i = 1i32;
rt.invoke(Call::Virtual, "java/text/NumberFormat", "setMaximumFractionDigits", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("java/text/DecimalFormat")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("0.0"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s1a = rt.get_static("java/math/RoundingMode", "HALF_UP", "Ljava/math/RoundingMode;")?.r();
rt.invoke(Call::Virtual, "java/text/DecimalFormat", "setRoundingMode", "(Ljava/math/RoundingMode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1d = f64::from_bits(0x40f81cd6e9e1b08a);
s0a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::D(s1d)])?.r();
s1a = l3a.clone();
s2d = f64::from_bits(0x3fa999999999999a);
s1a = rt.invoke(Call::Virtual, "java/text/NumberFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::D(s2d)])?.r();
s2a = l4a.clone();
s3d = f64::from_bits(0x3fd0000000000000);
s2a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s3a = l4a.clone();
s4d = f64::from_bits(0xbfd0000000000000);
s3a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s3a.clone()), Value::D(s4d)])?.r();
s4a = rt.new_object("java/text/DecimalFormat")?;
s5a = s4a.clone(); 
s6a = Some(rt.intern("000"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s5j = 7i64;
s4a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(J)Ljava/lang/String;", &[Value::R(s4a.clone()), Value::J(s5j)])?.r();
s5a = rt.new_object("java/text/DecimalFormat")?;
s6a = s5a.clone(); 
s7a = Some(rt.intern("#.##"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s6a.clone()), Value::R(s7a.clone())])?;
s6d = f64::from_bits(0x400921f9f01b866e);
s5a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s5a.clone()), Value::D(s6d)])?.r();
s6a = rt.new_object("java/text/DecimalFormat")?;
s7a = s6a.clone(); 
s8a = Some(rt.intern("#.##"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s7a.clone()), Value::R(s8a.clone())])?;
s7d = f64::from_bits(0x0);
s6a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s6a.clone()), Value::D(s7d)])?.r();
s7a = rt.new_object("java/text/DecimalFormat")?;
s8a = s7a.clone(); 
s9a = Some(rt.intern("#.##"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s8a.clone()), Value::R(s9a.clone())])?;
s8d = f64::from_bits(0x3fe0000000000000);
s7a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s7a.clone()), Value::D(s8d)])?.r();
s8a = rt.new_object("java/text/DecimalFormat")?;
s9a = s8a.clone(); 
s10a = Some(rt.intern("#.##"));
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s9a.clone()), Value::R(s10a.clone())])?;
s9d = f64::from_bits(0xbf50624dd2f1a9fc);
s8a = rt.invoke(Call::Virtual, "java/text/DecimalFormat", "format", "(D)Ljava/lang/String;", &[Value::R(s8a.clone()), Value::D(s9d)])?.r();
s0a = rt.concat("number \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone())), (b'L', Value::R(s7a.clone())), (b'L', Value::R(s8a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = Some(rt.intern("conf"));
s1a = Some(rt.intern(".txt"));
s2i = 0i32;
s2a = rt.new_ref_array("java/nio/file/attribute/FileAttribute", s2i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Files", "createTempFile", "(Ljava/lang/String;Ljava/lang/String;[Ljava/nio/file/attribute/FileAttribute;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = rt.new_object("java/io/BufferedWriter")?;
s1a = s0a.clone(); 
s2a = rt.new_object("conf/Conformance$Upper")?;
s3a = s2a.clone(); 
s4a = l6a.clone();
s5i = 0i32;
s5a = rt.new_ref_array("java/nio/file/OpenOption", s5i)?;
s4a = rt.invoke(Call::Static, "java/nio/file/Files", "newBufferedWriter", "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/BufferedWriter;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l5a.clone();
rt.enter(crate::m4_conformance::c31::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.invoke(Call::Special, "java/io/BufferedWriter", "<init>", "(Ljava/io/Writer;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l7a = s0a.take();
s0a = l7a.clone();
s1a = Some(rt.intern("hello "));
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l7a.clone();
s1a = Some(rt.intern("filter"));
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l7a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "newLine", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l7a.clone();
rt.invoke(Call::Virtual, "java/io/BufferedWriter", "close", "()V", &[Value::R(s0a.clone())])?;
pc = 361; continue 'run;
}
339 => {
l8a = s0a.take();
s0a = l7a.clone();
match rt.invoke(Call::Virtual, "java/io/BufferedWriter", "close", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 358; continue 'run;
}
349 => {
l9a = s0a.take();
s0a = l8a.clone();
s1a = l9a.clone();
rt.invoke(Call::Virtual, "java/lang/Throwable", "addSuppressed", "(Ljava/lang/Throwable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 358; continue 'run;
}
358 => {
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
361 => {
s0a = rt.new_object("conf/Conformance$Collecting")?;
s1a = s0a.clone(); 
rt.enter(crate::m4_conformance::c11::m0, &[Value::R(s1a.clone())])?;
l7a = s0a.take();
s0a = rt.new_object("java/io/PrintWriter")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
rt.invoke(Call::Special, "java/io/PrintWriter", "<init>", "(Ljava/io/Writer;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l8a = s0a.take();
s0a = l8a.clone();
s1a = Some(rt.intern("a=1"));
rt.invoke(Call::Virtual, "java/io/PrintWriter", "print", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l8a.clone();
rt.invoke(Call::Virtual, "java/io/PrintWriter", "flush", "()V", &[Value::R(s0a.clone())])?;
s0a = l8a.clone();
s1a = Some(rt.intern("b"));
rt.invoke(Call::Virtual, "java/io/PrintWriter", "print", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l8a.clone();
rt.invoke(Call::Virtual, "java/io/PrintWriter", "close", "()V", &[Value::R(s0a.clone())])?;
s0a = l6a.clone();
s0a = rt.invoke(Call::Static, "java/nio/file/Files", "readString", "(Ljava/nio/file/Path;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l7a.clone();
s2a = rt.get_field("conf/Conformance$Collecting", "into", "Ljava/lang/StringBuilder;", &s2a)?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.concat("writers \u{1} \u{1}\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l6a.clone();
rt.invoke(Call::Static, "java/nio/file/Files", "delete", "(Ljava/nio/file/Path;)V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 339; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 349; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = l0a.clone();
s1a = Some(rt.intern("a"));
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("b"));
s2i = 2i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("c"));
s2i = 3i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("d"));
s2i = 4i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("a"));
s0i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m4_conformance::c32::m31, descriptor: "(Ljava/lang/Integer;)Z", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "java/util/Collection", "removeIf", "(Ljava/util/function/Predicate;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 108; continue 'run;
}
108 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 152; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = Some(rt.intern("d"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 108; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = l1a.clone();
rt.invoke(Call::Interface, "java/util/Iterator", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 108; continue 'run;
}
152 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(rt.intern("z"));
s2i = 26i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s2a.clone())])?.i();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/util/Map", "values", "()Ljava/util/Collection;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l1a.clone();
s5a = Some(rt.intern("z"));
s4i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.i();
s0a = rt.concat("views \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'Z', Value::I(s4i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3i = 2i32;
s3a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s3i)])?.r();
s4i = 3i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s5i = 4i32;
s5a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s5i)])?.r();
s6i = 5i32;
s6a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s6i)])?.r();
s7i = 6i32;
s7a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s7i)])?.r();
s2a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 257; continue 'run;
}
257 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 292; continue 'run; }
pc = 266; continue 'run;
}
266 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
s0i = rt.irem(s0i, s1i)?;
if s0i != 0 { pc = 257; continue 'run; }
pc = 283; continue 'run;
}
283 => {
s0a = l3a.clone();
rt.invoke(Call::Interface, "java/util/Iterator", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 257; continue 'run;
}
292 => {
s0a = rt.new_object("java/util/Stack")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/Stack", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = Some(rt.intern("x"));
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l3a.clone();
s1a = Some(rt.intern("y"));
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l3a.clone();
s1a = Some(rt.intern("z"));
s0a = rt.invoke(Call::Virtual, "java/util/Stack", "push", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/util/Stack", "pop", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
s2a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/util/Stack", "peek", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s3a = l3a.clone();
s4a = Some(rt.intern("x"));
s3i = rt.invoke(Call::Virtual, "java/util/Stack", "search", "(Ljava/lang/Object;)I", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.i();
s4a = l3a.clone();
s4i = rt.invoke(Call::Virtual, "java/util/Stack", "empty", "()Z", &[Value::R(s4a.clone())])?.i();
s5a = l3a.clone();
s5a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s0a = rt.concat("iter remove \u{1} stack \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i)), (b'Z', Value::I(s4i)), (b'L', Value::R(s5a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m6, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m10, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m7, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m9, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m8, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m5, &[]))?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m11, &[]))?;
s0a = rt.make_lambda("conf/Conformance$Listener", "handle", "(Ljava/lang/String;I)I", Target::Mod { code: crate::m4_conformance::c32::m30, descriptor: "(Ljava/lang/String;I)I", is_static: true }, vec![]);
s1a = rt.make_lambda("conf/Conformance$Listener", "handle", "(Ljava/lang/String;I)I", Target::Mod { code: crate::m4_conformance::c32::m29, descriptor: "(Ljava/lang/String;I)I", is_static: true }, vec![]);
s0a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l0a = s0a.take();
s0a = Some(Obj::class("conf/Conformance"));
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getClassLoader", "()Ljava/lang/ClassLoader;", &[Value::R(s0a.clone())])?.r();
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Class", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(Obj::class("conf/Conformance$Listener"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = l0a.clone();
s2a = rt.make_lambda("java/lang/reflect/InvocationHandler", "invoke", "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m28, descriptor: "(Ljava/util/List;Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Static, "java/lang/reflect/Proxy", "newProxyInstance", "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Listener")?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("abc"));
s2i = 5i32;
s0i = rt.invoke(Call::Interface, "conf/Conformance$Listener", "handle", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "conf/Conformance$Listener", "tag", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2i = i32::from(rt.instance_of(&s2a, "conf/Conformance$Listener"));
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "conf/Conformance$Listener", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s3i = rt.invoke(Call::Static, "java/lang/reflect/Proxy", "isProxyClass", "(Ljava/lang/Class;)Z", &[Value::R(s3a.clone())])?.i();
s4a = l1a.clone();
s4a = rt.invoke(Call::Interface, "conf/Conformance$Listener", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("proxy \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'Z', Value::I(s2i)), (b'Z', Value::I(s3i)), (b'L', Value::R(s4a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = None;
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Class", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(Obj::class("java/lang/Runnable"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = rt.make_lambda("java/lang/reflect/InvocationHandler", "invoke", "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m27, descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Static, "java/lang/reflect/Proxy", "newProxyInstance", "(Ljava/lang/ClassLoader;[Ljava/lang/Class;Ljava/lang/reflect/InvocationHandler;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Runnable")?;
l2a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Interface, "java/lang/Runnable", "run", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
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
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m12, &[])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 19; continue 'run;
}
6 => {
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("proxies failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 19; continue 'run;
}
19 => {
s0a = Some(Obj::class("conf/Conformance$Settings"));
l0a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = Some(Obj::class("[Ljava/lang/String;"));
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s4a.clone())])?.i();
s5a = Some(Obj::class("conf/Conformance$Mode"));
s5i = rt.invoke(Call::Virtual, "java/lang/Class", "isEnum", "()Z", &[Value::R(s5a.clone())])?.i();
s6a = Some(Obj::class("conf/Conformance$Point"));
s6i = rt.invoke(Call::Virtual, "java/lang/Class", "isRecord", "()Z", &[Value::R(s6a.clone())])?.i();
s0a = rt.concat("class \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'Z', Value::I(s4i)), (b'Z', Value::I(s5i)), (b'Z', Value::I(s6i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredFields", "()[Ljava/lang/reflect/Field;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 86; continue 'run;
}
86 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 169; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getType", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s3a.clone())])?.i();
s3i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s3i)])?.i();
if s3i == 0 { pc = 129; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s3a = Some(rt.intern("/static"));
pc = 132; continue 'run;
}
129 => {
s3a = Some(rt.intern(""));
pc = 132; continue 'run;
}
132 => {
s4a = l5a.clone();
s4i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s4a.clone())])?.i();
s4i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isTransient", "(I)Z", &[Value::I(s4i)])?.i();
if s4i == 0 { pc = 149; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s4a = Some(rt.intern("/transient"));
pc = 152; continue 'run;
}
149 => {
s4a = Some(rt.intern(""));
pc = 152; continue 'run;
}
152 => {
s1a = rt.concat("\u{1}:\u{1}\u{1}\u{1}", &[], &[(b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l4i = l4i.wrapping_add(1i32);
pc = 86; continue 'run;
}
169 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("fields \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "conf/Conformance$Settings") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s1a = Some(rt.intern("name"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = l3a.clone();
s1i = 1i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setAccessible", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l3a.clone();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l3a.clone();
s2a = Some(Obj::class("conf/Conformance$Note"));
s1a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "conf/Conformance$Note") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = match rt.invoke(Call::Interface, "conf/Conformance$Note", "value", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l3a.clone();
s3a = Some(Obj::class("conf/Conformance$Note"));
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.check_cast(s2a.take(), "conf/Conformance$Note") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s2i = match rt.invoke(Call::Interface, "conf/Conformance$Note", "weight", "()I", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s3a = l3a.clone();
s4a = Some(Obj::class("conf/Conformance$Note"));
s3i = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "isAnnotationPresent", "(Ljava/lang/Class;)Z", &[Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = match rt.concat("field get \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'I', Value::I(s2i)), (b'Z', Value::I(s3i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l3a.clone();
s1a = l2a.clone();
s2a = Some(rt.intern("beta"));
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s1a = Some(rt.intern("maxCount"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l2a.clone();
s2i = 7i32;
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "setInt", "(Ljava/lang/Object;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l2a.clone();
s0a = match rt.get_field("conf/Conformance$Settings", "name", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l2a.clone();
s1i = match rt.get_field("conf/Conformance$Settings", "maxCount", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2a = l4a.clone();
s3a = l2a.clone();
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("field set \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'L', Value::R(s2a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s1a = Some(rt.intern("tags"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getGenericType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
l6a = s0a.take();
s0a = l6a.clone();
s0a = match rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l6a.clone();
s1a = match rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l0a.clone();
s3a = Some(rt.intern("limits"));
s2a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getGenericType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Interface, "java/lang/reflect/Type", "getTypeName", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("generic \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s1a = Some(rt.intern("twice"));
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = match rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l7a = s0a.take();
s0a = l7a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = l7a.clone();
s2a = l2a.clone();
s3i = 1i32;
s3a = match rt.new_ref_array("java/lang/Object", s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s4a = s3a.clone(); 
s5i = 0i32;
s6i = 21i32;
s6a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s6i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
match rt.array_store(&s4a, s5i, Value::R(s6a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l7a.clone();
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getReturnType", "()Ljava/lang/Class;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l7a.clone();
s3i = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getParameterCount", "()I", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s0a = match rt.concat("method \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'I', Value::I(s3i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = l0a.clone();
s1a = Some(rt.intern("missing"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredField", "(Ljava/lang/String;)Ljava/lang/reflect/Field;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
pc = 473; continue 'run;
}
458 => {
l8a = s0a.take();
s0a = l8a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/NoSuchFieldException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("no such field \u{1}", &[], &[(b'L', Value::R(s0a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 473; continue 'run;
}
473 => {
s0a = Some(Obj::class("conf/Conformance$Mode"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getEnumConstants", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Static, "java/util/Arrays", "toString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("enum constants \u{1}", &[], &[(b'L', Value::R(s0a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = Some(Obj::class("conf/Conformance$Point"));
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getRecordComponents", "()[Ljava/lang/reflect/RecordComponent;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l8a = s0a.take();
s0a = l8a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l8a.clone();
s2i = 0i32;
s1a = match rt.array_load(&s1a, s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "java/lang/reflect/RecordComponent", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = l8a.clone();
s3i = 1i32;
s2a = match rt.array_load(&s2a, s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/RecordComponent", "getType", "()Ljava/lang/Class;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l8a.clone();
s4i = 0i32;
s3a = match rt.array_load(&s3a, s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Virtual, "java/lang/reflect/RecordComponent", "getAccessor", "()Ljava/lang/reflect/Method;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = match rt.new_object("conf/Conformance$Point") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s5a = s4a.clone(); 
s6i = 3i32;
s7i = 4i32;
match rt.enter(crate::m4_conformance::c25::m0, &[Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s5i = 0i32;
s5a = match rt.new_ref_array("java/lang/Object", s5i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("record \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = Some(rt.intern("java.lang.String"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = Some(rt.intern("conf.Conformance$Settings"));
s1a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("forName \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s0a = Some(rt.intern("com.example.Missing"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
pc = 603; continue 'run;
}
588 => {
l9a = s0a.take();
s0a = l9a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/ClassNotFoundException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("not found \u{1}", &[], &[(b'L', Value::R(s0a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 603; continue 'run;
}
603 => {
s0a = Some(Obj::class("java/lang/Number"));
s1a = Some(Obj::class("java/lang/Integer"));
s0i = match rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s1a = Some(Obj::class("java/lang/Integer"));
s2a = Some(Obj::class("java/lang/Number"));
s1i = match rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2a = Some(Obj::class("java/lang/CharSequence"));
s3a = Some(rt.intern("s"));
s2i = match rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s3a = Some(Obj::class("java/lang/Object"));
s3a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = match rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = Some(Obj::class("conf/Conformance$Settings"));
s4a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s4a = match rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s0a = match rt.concat("assignable \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'Z', Value::I(s0i)), (b'Z', Value::I(s1i)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 669; continue 'run;
}
656 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("reflection failed \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 669; continue 'run;
}
669 => {
s0a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s1i = 3i32;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1i = 1i32;
s2i = 42i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
rt.invoke(Call::Static, "java/lang/reflect/Array", "set", "(Ljava/lang/Object;ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Array", "getLength", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s2i = 1i32;
s1a = rt.invoke(Call::Static, "java/lang/reflect/Array", "get", "(Ljava/lang/Object;I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("array \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 6; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 656; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldException") { s0a = Some(thrown.0); pc = 458; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 656; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassNotFoundException") { s0a = Some(thrown.0); pc = 588; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 656; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/GsonBuilder")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c14::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "create", "()Lcom/google/gson/Gson;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("conf/Conformance$Settings")?;
s2a = s1a.clone(); 
rt.enter(crate::m4_conformance::c28::m0, &[Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.concat("gson to \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = Some(rt.intern("{\"name\":\"from json\",\"max_count\":11,\"tags\":[\"p\"],\"limits\":{\"z\":26},\"inner\":{\"label\":\"deep\",\"count\":4}}"));
s2a = Some(Obj::class("conf/Conformance$Settings"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Settings")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("conf/Conformance$Settings", "name", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1i = rt.get_field("conf/Conformance$Settings", "maxCount", "I", &s1a)?.i();
s2a = l2a.clone();
s2d = rt.get_field("conf/Conformance$Settings", "ratio", "D", &s2a)?.d();
s3a = l2a.clone();
s3a = rt.get_field("conf/Conformance$Settings", "tags", "Ljava/util/List;", &s3a)?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l2a.clone();
s4a = rt.get_field("conf/Conformance$Settings", "limits", "Ljava/util/Map;", &s4a)?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s5a = l2a.clone();
s5a = rt.get_field("conf/Conformance$Settings", "inner", "Lconf/Conformance$Inner;", &s5a)?.r();
s5a = rt.get_field("conf/Conformance$Inner", "label", "Ljava/lang/String;", &s5a)?.r();
s6a = l2a.clone();
s6a = rt.get_field("conf/Conformance$Settings", "inner", "Lconf/Conformance$Inner;", &s6a)?.r();
s6a = rt.get_field("conf/Conformance$Inner", "count", "Ljava/lang/Integer;", &s6a)?.r();
s0a = rt.concat("gson from \u{1} \u{1} \u{1} \u{1} \u{1} \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'I', Value::I(s1i)), (b'D', Value::D(s2d)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone())), (b'L', Value::R(s5a.clone())), (b'L', Value::R(s6a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = Some(rt.intern("[1, 2, null, 4]"));
s2a = rt.new_object("conf/Conformance$4")?;
s3a = s2a.clone(); 
rt.enter(crate::m4_conformance::c6::m0, &[Value::R(s3a.clone())])?;
s2a = rt.invoke(Call::Virtual, "conf/Conformance$4", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Ljava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("gson generic \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = Some(rt.intern("{\"a\": [1, 2.5, \"s\", null, true], \"b\": {\"c\": null}}"));
s0a = rt.init("com/google/gson/JsonParser").and_then(|()| rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c24::m1, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonObject", "()Lcom/google/gson/JsonObject;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = Some(rt.intern("a"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "get", "(Ljava/lang/String;)Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonArray", "()Lcom/google/gson/JsonArray;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l4a.clone();
s2a = Some(rt.intern("a"));
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "get", "(Ljava/lang/String;)Lcom/google/gson/JsonElement;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonArray", "()Lcom/google/gson/JsonArray;", &[Value::R(s1a.clone())])?.r();
s2i = 1i32;
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "get", "(I)Lcom/google/gson/JsonElement;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1d = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsDouble", "()D", &[Value::R(s1a.clone())])?.d();
s2a = l4a.clone();
s3a = Some(rt.intern("b"));
s2a = rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "getAsJsonObject", "(Ljava/lang/String;)Lcom/google/gson/JsonObject;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("c"));
s2a = rt.invoke(Call::Virtual, "com/google/gson/JsonObject", "get", "(Ljava/lang/String;)Lcom/google/gson/JsonElement;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonNull", "()Z", &[Value::R(s2a.clone())])?.i();
s3a = l4a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s0a = rt.concat("gson tree \u{1} \u{1} \u{1} \u{1}", &[], &[(b'I', Value::I(s0i)), (b'D', Value::D(s1d)), (b'Z', Value::I(s2i)), (b'L', Value::R(s3a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = Some(rt.intern("{\"key.one\": \"One\", \"key.two\": null}"));
s2a = rt.new_object("conf/Conformance$5")?;
s3a = s2a.clone(); 
rt.enter(crate::m4_conformance::c7::m0, &[Value::R(s3a.clone())])?;
s2a = rt.invoke(Call::Virtual, "conf/Conformance$5", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Ljava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("gson map \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("com/google/gson/GsonBuilder")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c14::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "setPrettyPrinting", "()Lcom/google/gson/GsonBuilder;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "create", "()Lcom/google/gson/Gson;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("k"));
s2i = 1i32;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s1a = rt.invoke(Call::Static, "java/util/Map", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("\n"));
s2a = Some(rt.intern("|"));
s0a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.concat("gson pretty \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = Some(rt.intern("{bad"));
s2a = Some(Obj::class("conf/Conformance$Settings"));
s0a = match rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 310; continue 'run;
}
292 => {
l6a = s0a.take();
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("gson error \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
pc = 310; continue 'run;
}
310 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/google/gson/JsonSyntaxException") { s0a = Some(thrown.0); pc = 292; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
pc = match s0i { 1i32 => 36, 2i32 => 40, 3i32 => 44, 4i32 => 48, 5i32 => 52, _ => 56 }; continue 'run;
}
36 => {
s0a = Some(rt.intern("one"));
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = Some(rt.intern("two"));
return Ok(Value::R(s0a.clone()));
}
44 => {
s0a = Some(rt.intern("three"));
return Ok(Value::R(s0a.clone()));
}
48 => {
s0a = Some(rt.intern("four"));
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = Some(rt.intern("five"));
return Ok(Value::R(s0a.clone()));
}
56 => {
s0a = Some(rt.intern("many"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
pc = match s0i { -3i32 => 36, 100i32 => 39, 1000i32 => 41, _ => 43 }; continue 'run;
}
36 => {
s0i = 30i32;
return Ok(Value::I(s0i));
}
39 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
41 => {
s0i = 2i32;
return Ok(Value::I(s0i));
}
43 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
s0i = -1i32;
l2i = s0i;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 2112i32 => 94, 101380i32 => 80, 3436774i32 => 66, 93029210i32 => 52, _ => 119 }; continue 'run;
}
52 => {
s0a = l1a.clone();
s1a = Some(rt.intern("apple"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 119; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0i = 0i32;
l2i = s0i;
pc = 119; continue 'run;
}
66 => {
s0a = l1a.clone();
s1a = Some(rt.intern("pear"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 119; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0i = 1i32;
l2i = s0i;
pc = 119; continue 'run;
}
80 => {
s0a = l1a.clone();
s1a = Some(rt.intern("fig"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 119; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0i = 2i32;
l2i = s0i;
pc = 119; continue 'run;
}
94 => {
s0a = l1a.clone();
s1a = Some(rt.intern("BB"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 108; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0i = 4i32;
l2i = s0i;
pc = 119; continue 'run;
}
108 => {
s0a = l1a.clone();
s1a = Some(rt.intern("Aa"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 119; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0i = 3i32;
l2i = s0i;
pc = 119; continue 'run;
}
119 => {
s0i = l2i;
pc = match s0i { 0i32 => 156, 1i32 => 160, 2i32 => 160, 3i32 => 164, 4i32 => 168, _ => 172 }; continue 'run;
}
156 => {
s0i = 1i32;
pc = 173; continue 'run;
}
160 => {
s0i = 2i32;
pc = 173; continue 'run;
}
164 => {
s0i = 3i32;
pc = 173; continue 'run;
}
168 => {
s0i = 4i32;
pc = 173; continue 'run;
}
172 => {
s0i = 0i32;
pc = 173; continue 'run;
}
173 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "conf/Conformance$Color", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 42, 1i32 => 48, 2i32 => 54, _ => 32 }; continue 'run;
}
32 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
42 => {
s0a = Some(rt.intern("r"));
pc = 57; continue 'run;
}
48 => {
s0a = Some(rt.intern("g"));
pc = 57; continue 'run;
}
54 => {
s0a = Some(rt.intern("b"));
pc = 57; continue 'run;
}
57 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s1i = l2i;
s0i = calcite_modkit::jdk::type_switch(rt, &[calcite_modkit::jdk::Label::Class("conf/Conformance$Circle"), calcite_modkit::jdk::Label::Class("conf/Conformance$Circle"), calcite_modkit::jdk::Label::Class("conf/Conformance$Rect"), calcite_modkit::jdk::Label::Class("java/lang/String"), calcite_modkit::jdk::Label::Class("java/lang/Integer")], &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = match s0i { -1i32 => 196, 0i32 => 48, 1i32 => 79, 2i32 => 91, 3i32 => 156, 4i32 => 175, _ => 202 }; continue 'run;
}
48 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Circle")?;
l3a = s0a.take();
s0a = l3a.clone();
s0d = rt.invoke(Call::Virtual, "conf/Conformance$Circle", "r", "()D", &[Value::R(s0a.clone())])?.d();
s1d = f64::from_bits(0x3ff0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i > 0 { pc = 67; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0i = 1i32;
l2i = s0i;
pc = 4; continue 'run;
}
67 => {
s0a = l3a.clone();
s0d = rt.invoke(Call::Virtual, "conf/Conformance$Circle", "area", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.concat("big circle \u{1}", &[], &[(b'D', Value::D(s0d))])?;
pc = 208; continue 'run;
}
79 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Circle")?;
l4a = s0a.take();
s0a = Some(rt.intern("circle"));
pc = 208; continue 'run;
}
91 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Rect")?;
l5a = s0a.take();
s0a = l5a.clone();
s0i = match rt.invoke(Call::Virtual, "conf/Conformance$Rect", "w", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l8i = s0i;
s0i = l8i;
l9i = s0i;
s0i = 1i32;
if s0i == 0 { pc = 138; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0i = l8i;
l6i = s0i;
s0a = l5a.clone();
s0i = match rt.invoke(Call::Virtual, "conf/Conformance$Rect", "h", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
l8i = s0i;
s0i = l8i;
l9i = s0i;
s0i = 1i32;
if s0i == 0 { pc = 138; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0i = l8i;
l7i = s0i;
pc = 143; continue 'run;
}
138 => {
s0i = 3i32;
l2i = s0i;
pc = 4; continue 'run;
}
143 => {
s0i = l6i;
s1i = l7i;
s0i = s0i.wrapping_mul(s1i);
s0a = rt.concat("rect \u{1}", &[], &[(b'I', Value::I(s0i))])?;
pc = 208; continue 'run;
}
156 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.concat("string of \u{1}", &[], &[(b'I', Value::I(s0i))])?;
pc = 208; continue 'run;
}
175 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l9a = s0a.take();
s0a = l9a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.concat("int \u{1}", &[], &[(b'I', Value::I(s0i))])?;
pc = 208; continue 'run;
}
196 => {
s0a = Some(rt.intern("null!"));
pc = 208; continue 'run;
}
202 => {
s0a = Some(rt.intern("other"));
pc = 208; continue 'run;
}
208 => {
return Ok(Value::R(s0a.clone()));
}
209 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Throwable", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 209; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Throwable") { s0a = Some(thrown.0); pc = 209; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = l1i;
s0i = match rt.idiv(s0i, s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.concat("\u{1}", &[], &[(b'I', Value::I(s0i))]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
9 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/ArithmeticException", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("err:\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArithmeticException") { s0a = Some(thrown.0); pc = 9; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = match rt.get_static("conf/Conformance", "counter", "I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
match rt.put_static("conf/Conformance", "counter", Value::I(s0i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = l0i;
if s0i == 0 { pc = 23; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = match rt.new_object("java/lang/IllegalArgumentException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("x"));
match rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
23 => {
s0i = 1i32;
l1i = s0i;
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 10i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
s0i = l1i;
return Ok(Value::I(s0i));
}
36 => {
l1a = s0a.take();
s0i = 2i32;
l2i = s0i;
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 10i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
s0i = l2i;
return Ok(Value::I(s0i));
}
50 => {
l3a = s0a.take();
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 10i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 36; continue 'run; } s0a = Some(thrown.0); pc = 50; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i != 0 { pc = 15; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = match rt.new_object("java/lang/IllegalStateException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("bottom"));
match rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
15 => {
s0i = l0i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
match rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m22, &[Value::I(s0i)])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
pc = 43; continue 'run;
}
32 => {
l1a = s0a.take();
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
s0a = l1a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
43 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 32; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_conformance::c32::m26, descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 2i32;
if s0i >= s1i { pc = 9; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = l0i;
pc = 22; continue 'run;
}
9 => {
s0i = l0i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s0i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m24, &[Value::I(s0i)]))?.i();
s1i = l0i;
s2i = 2i32;
s1i = s1i.wrapping_sub(s2i);
s1i = rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m24, &[Value::I(s1i)]))?.i();
s0i = s0i.wrapping_add(s1i);
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 1i64;
l1j = s0j;
s0i = 2i32;
l3i = s0i;
pc = 4; continue 'run;
}
4 => {
s0i = l3i;
s1i = l0i;
if s0i > s1i { pc = 20; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0j = l1j;
s1i = l3i;
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
l1j = s0j;
l3i = l3i.wrapping_add(1i32);
pc = 4; continue 'run;
}
20 => {
s0j = l1j;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 100i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
if s1a.is_some() { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s1i = 1i32;
pc = 22; continue 'run;
}
21 => {
s1i = 0i32;
pc = 22; continue 'run;
}
22 => {
s0a = rt.concat("proxy run \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'Z', Value::I(s1i))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = Some(Obj::class("java/lang/Object"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 19; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("proxy:\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "isDefault", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("default \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
36 => {
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 47; continue 'run;
}
47 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 90; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "conf/Conformance$Listener")?;
l6a = s0a.take();
s0i = l4i;
s1a = l2a.clone();
s2a = l6a.clone();
s3a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l4i = s0i;
pc = 47; continue 'run;
}
90 => {
s0i = l4i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 3i32;
if s0i != s1i { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("ran "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 4i32;
if s0i <= s1i { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("\u{1}/\u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Throwable", "getMessage", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("recovered \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.concat("invoker \u{1} \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
rt.init("conf/Conformance").and_then(|()| rt.enter(crate::m4_conformance::c32::m2, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 3i32;
if s0i <= s1i { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/regex/MatchResult", "group", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.concat("\u{1}!", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 4i32;
if s0i <= s1i { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("conf/Conformance", "counter", "I")?.i();
s1i = 100i32;
s0i = s0i.wrapping_add(s1i);
rt.put_static("conf/Conformance", "counter", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = l0i;
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_mul(s1i);
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/Conformance",
    super_name: "java/lang/Object",
    interfaces: &["net/fabricmc/api/ModInitializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onInitialize", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "out", descriptor: "(Ljava/lang/Object;)V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "run", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "more", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ordering", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "bitsAndThreads", descriptor: "()V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "byteStreams", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "misc", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "math", descriptor: "()V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "formats", descriptor: "()V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "views", descriptor: "()V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "proxies", descriptor: "()V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reflection", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "gson", descriptor: "()V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "table", descriptor: "(I)Ljava/lang/String;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookup", descriptor: "(I)I", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "strings", descriptor: "(Ljava/lang/String;)I", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "colorName", descriptor: "(Lconf/Conformance$Color;)Ljava/lang/String;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "describe", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "safeDivide", descriptor: "(II)Ljava/lang/String;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFinally", descriptor: "(Z)I", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nested", descriptor: "(I)V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compose", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/function/Function;", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;C:Ljava/lang/Object;>(Ljava/util/function/Function<TB;TC;>;Ljava/util/function/Function<TA;TB;>;)Ljava/util/function/Function<TA;TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fib", descriptor: "(I)I", is_static: true, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "factorial", descriptor: "(I)J", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compose$0", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$proxies$3", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$proxies$2", descriptor: "(Ljava/util/List;Ljava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$proxies$1", descriptor: "(Ljava/lang/String;I)I", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$proxies$0", descriptor: "(Ljava/lang/String;I)I", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$views$0", descriptor: "(Ljava/lang/Integer;)Z", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$misc$0", descriptor: "(Ljava/lang/String;Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$bitsAndThreads$0", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$ordering$0", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$9", descriptor: "(Ljava/lang/String;Ljava/lang/Throwable;)Ljava/lang/String;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$8", descriptor: "(Ljava/lang/Throwable;)Ljava/lang/String;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$7", descriptor: "(Ljava/lang/String;)Ljava/lang/Character;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$6", descriptor: "(Ljava/lang/String;Ljava/lang/String;)V", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$5", descriptor: "(Ljava/util/List;Ljava/lang/String;)V", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$4", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$3", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$2", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$1", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$more$0", descriptor: "(Ljava/util/regex/MatchResult;)Ljava/lang/String;", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$5", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$4", descriptor: "(Ljava/lang/Integer;)Z", is_static: true, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$3", descriptor: "()V", is_static: true, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$2", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$1", descriptor: "(II)I", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$run$0", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "counter", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x8, signature: None, annotations: &[] } }, FieldInfo { name: "BIG", descriptor: "J", is_static: true, constant: Some(Constant::Long(9000000000)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
