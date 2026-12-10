#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0i != 0 { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "EMPTY_ARRAY", "[F")?.r();
return Ok(Value::R(s0a.clone()));
}
8 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s0a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m0, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Initial capacity ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l1i;
if s0i != 0 { pc = 50; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s1a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "EMPTY_ARRAY", "[F")?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
pc = 57; continue 'run;
}
50 => {
s0a = l0a.clone();
s1i = l1i;
s1a = rt.new_array(b'F', s1i)?;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
pc = 57; continue 'run;
}
57 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.enter(crate::m7_library_fastutil::c5841::m3, &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "DEFAULT_EMPTY_ARRAY", "[F")?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m1, &[Value::R(s1a.clone())]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 100; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.enter(crate::m7_library_fastutil::c5841::m3, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatList"));
if s0i == 0 { pc = 80; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatList")?;
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = 0i32;
s4a = l0a.clone();
s5a = l1a.clone();
s5i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s5a.clone())])?.i();
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s5a, Value::I(s6i))?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 100; continue 'run;
}
80 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatIterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5959::m18, &[Value::R(s1a.clone())]))?.r();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s1i = rt.init("it/unimi/dsi/fastutil/floats/FloatIterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5959::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 100; continue 'run;
}
100 => {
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m1, &[Value::R(s1a.clone())]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 97; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.enter(crate::m7_library_fastutil::c5841::m3, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatList"));
if s0i == 0 { pc = 80; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatList")?;
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = 0i32;
s4a = l0a.clone();
s5a = l1a.clone();
s5i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "size", "()I", &[Value::R(s5a.clone())])?.i();
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s5a, Value::I(s6i))?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 97; continue 'run;
}
80 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatIterator;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s1i = rt.init("it/unimi/dsi/fastutil/floats/FloatIterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5959::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 97; continue 'run;
}
97 => {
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4742::m0, &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m1, &[Value::R(s1a.clone())]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 67; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.enter(crate::m7_library_fastutil::c5841::m3, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = 0i32;
s4a = l0a.clone();
s5a = l1a.clone();
s5i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s5a.clone())])?.i();
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s5a, Value::I(s6i))?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 67; continue 'run;
}
67 => {
return Ok(Value::Void);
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
s1a = l1a.clone();
s2i = 0i32;
s3a = l1a.clone();
s3i = rt.array_length(&s3a)?;
rt.enter(crate::m7_library_fastutil::c5841::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l3i;
rt.enter(crate::m7_library_fastutil::c5841::m4, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = l2i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = 0i32;
s4i = l3i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5841::m5, &[Value::R(s0a.clone())])?;
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Float")?;
s1f = rt.invoke(Call::Virtual, "java/lang/Float", "floatValue", "()F", &[Value::R(s1a.clone())])?.f();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "add", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
pc = 4; continue 'run;
}
33 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5841::m5, &[Value::R(s0a.clone())])?;
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 27; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s1a.clone())])?.f();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "add", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
pc = 4; continue 'run;
}
27 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 25; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "DEFAULT_EMPTY_ARRAY", "[F")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l1i;
s1i = 10i32;
if s0i > s1i { pc = 26; continue 'run; }
pc = 25; continue 'run;
}
25 => {
return Ok(Value::Void);
}
26 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2i = l1i;
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m3, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 68; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 68; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i > s1i { pc = 10; continue 'run; }
pc = 9; continue 'run;
}
9 => {
return Ok(Value::Void);
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrays", "DEFAULT_EMPTY_ARRAY", "[F")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s0j = s0i as i64;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
s2i = 1i32;
s1i = s1i.wrapping_shr(s2i as u32);
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
s1j = 2147483639i64;
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s1i = l1i;
s1j = s1i as i64;
s0j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s0i = s0j as i32;
l1i = s0i;
pc = 60; continue 'run;
}
51 => {
s0i = l1i;
s1i = 10i32;
if s0i >= s1i { pc = 60; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = 10i32;
l1i = s0i;
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2i = l1i;
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 102; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 102; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
102 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m7_library_fastutil::c5841::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i == s1i { pc = 44; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 44; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2f = l2f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 87; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 87; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
87 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m7_library_fastutil::c5841::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s2a, Value::I(s3i))?;
s2f = l1f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 53; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 53; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
53 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i < s1i { pc = 52; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than or equal to list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s0f = rt.array_load(&s0a, s1i)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 36; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i != s1i { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
30 => {
l3i = l3i.wrapping_add(1i32);
pc = 7; continue 'run;
}
36 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 32; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0f = l1f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
s1a = l2a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
s1i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s1f)])?.i();
if s0i != s1i { pc = 10; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
32 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i < s1i { pc = 52; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than or equal to list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1i = l1i;
s0f = rt.array_load(&s0a, s1i)?.f();
l3f = s0f;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i == s1i { pc = 94; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l2a.clone();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l2a.clone();
s3i = l1i;
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 94; continue 'run;
}
94 => {
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 117; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 117; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
117 => {
s0f = l3f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1f: f32 = 0f32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1f = l1f;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "indexOf", "(F)I", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s1i = l2i;
s0f = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "removeFloat", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 45; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 45; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
45 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2f: f32 = 0f32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i < s1i { pc = 52; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than or equal to list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
52 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s0f = rt.array_load(&s0a, s1i)?.f();
l3f = s0f;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2f = l2f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0f = l3f;
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 31; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 31; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 25; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2i = l1i;
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
pc = 25; continue 'run;
}
25 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i <= s1i { pc = 46; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l1i;
s3f = f32::from_bits(0x0);
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([FIIF)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::F(s3f)])?;
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "trim", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 21; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 22; continue 'run; }
pc = 21; continue 'run;
}
21 => {
return Ok(Value::Void);
}
22 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
s0a = rt.new_array(b'F', s0i)?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l2a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 78; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 78; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
78 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
s1i = l2i;
if s0i <= s1i { pc = 70; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Start index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than end index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m7_library_fastutil::c5840::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l2a.clone();
s3i = l3i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/Arrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c4::m1, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l2i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l2i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l2i;
s3i = l1i;
s2i = s2i.wrapping_sub(s3i);
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m7_library_fastutil::c5841::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
s1i = l3i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i <= s1i { pc = 70; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
70 => {
s0a = l2a.clone();
s1i = l3i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 30; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
l3i = l3i.wrapping_add(1i32);
pc = 7; continue 'run;
}
30 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatList"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "it/unimi/dsi/fastutil/floats/FloatList")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "addAll", "(ILit/unimi/dsi/fastutil/floats/FloatList;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
17 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i != 0 { pc = 35; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
35 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m7_library_fastutil::c5841::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l3i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "iterator", "()Lit/unimi/dsi/fastutil/floats/FloatIterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 84; continue 'run;
}
84 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 110; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
l1i = l1i.wrapping_add(1i32);
s2a = l4a.clone();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 84; continue 'run;
}
110 => {
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 136; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 136; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
136 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i != 0 { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
18 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.enter(crate::m7_library_fastutil::c5841::m19, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l3i;
s3i = s3i.wrapping_add(s4i);
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
s5i = l1i;
s4i = s4i.wrapping_sub(s5i);
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3i = l1i;
s4i = l3i;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatList", "getElements", "(I[FII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = rt.get_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 98; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 98; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
98 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 48; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l4i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatCollection", "contains", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l2a.clone();
s3i = l4i;
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 42; continue 'run;
}
42 => {
l4i = l4i.wrapping_add(1i32);
pc = 10; continue 'run;
}
48 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1i = l3i;
if s0i == s1i { pc = 60; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0i = 1i32;
pc = 61; continue 'run;
}
60 => {
s0i = 0i32;
pc = 61; continue 'run;
}
61 => {
l4i = s0i;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 48; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l4i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatPredicate", "test", "(F)Z", &[Value::R(s0a.clone()), Value::F(s1f)])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s2a = l2a.clone();
s3i = l4i;
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 42; continue 'run;
}
42 => {
l4i = l4i.wrapping_add(1i32);
pc = 10; continue 'run;
}
48 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s0a)?.i();
s1i = l3i;
if s0i == s1i { pc = 60; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0i = 1i32;
pc = 61; continue 'run;
}
60 => {
s0i = 0i32;
pc = 61; continue 'run;
}
61 => {
l4i = s0i;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
s0i = l4i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 22; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l1a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l1a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s4a)?.i();
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "ensureIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m7_library_fastutil::c5836::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$Spliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5837::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m59, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 32; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
s3a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m61, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 32; continue 'run;
}
32 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 32; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
s3a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m51, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 32; continue 'run;
}
32 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = Some(Obj::class("it/unimi/dsi/fastutil/floats/FloatArrayList"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 42; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s3a)?.i();
s2a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m0, &[Value::R(s2a.clone()), Value::I(s3i)]))?.r();
s3i = 0i32;
rt.enter(crate::m7_library_fastutil::c5841::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", &s0a, Value::I(s1i))?;
pc = 78; continue 'run;
}
42 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l1a = s0a.take();
pc = 63; continue 'run;
}
53 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/InternalError")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.invoke(Call::Special, "java/lang/InternalError", "<init>", "(Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
63 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s2a)?.i();
s1a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrayList").and_then(|()| rt.enter(crate::m7_library_fastutil::c5841::m0, &[Value::R(s1a.clone()), Value::I(s2i)]))?.r();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s0a, Value::R(s1a.clone()))?;
pc = 78; continue 'run;
}
78 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/CloneNotSupportedException") { s0a = Some(thrown.0); pc = 53; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 49; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 49; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
49 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 69; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l3a.clone();
s1i = l2i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l4a.clone();
s2i = l2i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i == 0 { pc = 49; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i != 0 { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
22 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "equals", "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
38 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList"));
if s0i == 0 { pc = 54; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList")?;
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
54 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c4742::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6f: f32 = 0f32;
let mut l7f: f32 = 0f32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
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
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l4a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 36; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = l2i;
s1i = l3i;
if s0i != s1i { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
36 => {
s0i = 0i32;
l9i = s0i;
pc = 39; continue 'run;
}
39 => {
s0i = l9i;
s1i = l2i;
if s0i >= s1i { pc = 87; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0i = l9i;
s1i = l3i;
if s0i >= s1i { pc = 87; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l4a.clone();
s1i = l9i;
s0f = rt.array_load(&s0a, s1i)?.f();
l6f = s0f;
s0a = l5a.clone();
s1i = l9i;
s0f = rt.array_load(&s0a, s1i)?.f();
l7f = s0f;
s0f = l6f;
s1f = l7f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
s1i = s0i; 
l8i = s1i;
if s0i == 0 { pc = 81; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0i = l8i;
return Ok(Value::I(s0i));
}
81 => {
l9i = l9i.wrapping_add(1i32);
pc = 39; continue 'run;
}
87 => {
s0i = l9i;
s1i = l3i;
if s0i >= s1i { pc = 97; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0i = -1i32;
pc = 108; continue 'run;
}
97 => {
s0i = l9i;
s1i = l2i;
if s0i >= s1i { pc = 107; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0i = 1i32;
pc = 108; continue 'run;
}
107 => {
s0i = 0i32;
pc = 108; continue 'run;
}
108 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "compareTo", "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList"));
if s0i == 0 { pc = 33; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList")?;
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "compareTo", "(Ljava/util/List;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_neg();
return Ok(Value::I(s0i));
}
33 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c4742::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "defaultWriteObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 11; continue 'run;
}
11 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 32; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeFloat", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
l3i = l3i.wrapping_add(1i32);
pc = 11; continue 'run;
}
32 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m55(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "defaultReadObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
s1a = rt.new_array(b'F', s1i)?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", &s1a, Value::R(s2a.clone()))?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 18; continue 'run;
}
18 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 39; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s1i = l3i;
s2a = l1a.clone();
s2f = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
l3i = l3i.wrapping_add(1i32);
pc = 18; continue 'run;
}
39 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "spliterator", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "subList", "(II)Lit/unimi/dsi/fastutil/floats/FloatList;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m58(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/List")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "compareTo", "(Ljava/util/List;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "clone", "()Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("it/unimi/dsi/fastutil/floats/FloatArrayList"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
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
rt.put_static("it/unimi/dsi/fastutil/floats/FloatArrayList", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatArrayList",
    super_name: "it/unimi/dsi/fastutil/floats/AbstractFloatList",
    interfaces: &["java/util/RandomAccess", "java/lang/Cloneable", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "copyArraySafe", descriptor: "([FI)[F", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyArrayFromSafe", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;)[F", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FZ)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "initArrayFromCapacity", descriptor: "(I)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+Ljava/lang/Float;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatCollection;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatList;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([F)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([FII)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+Ljava/lang/Float;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "elements", descriptor: "()[F", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([FI)Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([F)Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "([F)Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "(I)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "(I)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IF)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(F)Z", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "(I)F", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(F)I", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(F)I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeFloat", descriptor: "(I)F", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rem", descriptor: "(F)Z", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IF)F", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "(I)V", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "()V", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "(I)V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[FII)V", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "(II)V", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[FII)V", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[FII)V", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/floats/FloatCollection;)Z", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/floats/FloatList;)Z", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatCollection;)Z", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatPredicate;)Z", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([F)[F", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sort", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;)Z", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;)I", is_static: false, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/util/List;)I", is_static: false, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<+Ljava/lang/Float;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "writeObject", descriptor: "(Ljava/io/ObjectOutputStream;)V", is_static: false, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m55 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m58 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-7046029254386353130)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_INITIAL_CAPACITY", descriptor: "I", is_static: true, constant: Some(Constant::Int(10)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "a", descriptor: "[F", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
