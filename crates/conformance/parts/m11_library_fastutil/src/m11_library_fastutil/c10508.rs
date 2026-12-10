#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = Some(Obj::class("[Ljava/lang/Object;"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = l1i;
if s0i != 0 { pc = 21; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "EMPTY_ARRAY", "[Ljava/lang/Object;")?.r();
pc = 25; continue 'run;
}
21 => {
s0i = l1i;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1i = l1i;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m1, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l3a.clone();
s3i = 0i32;
s4i = l2i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 15; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m2, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
pc = 16; continue 'run;
}
15 => {
s0a = l0a.clone();
pc = 16; continue 'run;
}
16 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/Arrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c4::m2, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
s2a = l3a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l4i = s0i;
pc = 3; continue 'run;
}
3 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 27; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
l4i = l4i.wrapping_add(1i32);
l1i = l1i.wrapping_add(1i32);
l2i = l2i.wrapping_add(1i32);
pc = 3; continue 'run;
}
27 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l1i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l5i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l1i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s3i = l3i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l6i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s3i = l3i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l7i = s0i;
s0i = l5i;
if s0i >= 0 { pc = 72; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = l7i;
if s0i >= 0 { pc = 59; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0i = l2i;
pc = 91; continue 'run;
}
59 => {
s0i = l6i;
if s0i >= 0 { pc = 68; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0i = l3i;
pc = 91; continue 'run;
}
68 => {
s0i = l1i;
pc = 91; continue 'run;
}
72 => {
s0i = l7i;
if s0i <= 0 { pc = 81; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = l2i;
pc = 91; continue 'run;
}
81 => {
s0i = l6i;
if s0i <= 0 { pc = 90; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0i = l3i;
pc = 91; continue 'run;
}
90 => {
s0i = l1i;
pc = 91; continue 'run;
}
91 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
l4i = s0i;
pc = 3; continue 'run;
}
3 => {
s0i = l4i;
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i >= s1i { pc = 87; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = l4i;
l5i = s0i;
s0i = l4i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l6i = s0i;
pc = 21; continue 'run;
}
21 => {
s0i = l6i;
s1i = l2i;
if s0i >= s1i { pc = 54; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s1a = l0a.clone();
s2i = l6i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l0a.clone();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i >= 0 { pc = 48; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = l6i;
l5i = s0i;
pc = 48; continue 'run;
}
48 => {
l6i = l6i.wrapping_add(1i32);
pc = 21; continue 'run;
}
54 => {
s0i = l5i;
s1i = l4i;
if s0i == s1i { pc = 81; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1i = l4i;
s2a = l0a.clone();
s3i = l5i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1i = l5i;
s2a = l6a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 81; continue 'run;
}
81 => {
l4i = l4i.wrapping_add(1i32);
pc = 3; continue 'run;
}
87 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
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
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0i = l4i;
s1i = 16i32;
if s0i >= s1i { pc = 20; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m21, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
20 => {
s0i = l1i;
s1i = l4i;
s2i = 2i32;
s1i = rt.idiv(s1i, s2i)?;
s0i = s0i.wrapping_add(s1i);
l5i = s0i;
s0i = l1i;
l6i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l7i = s0i;
s0i = l4i;
s1i = 128i32;
if s0i <= s1i { pc = 112; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = l4i;
s1i = 8i32;
s0i = rt.idiv(s0i, s1i)?;
l8i = s0i;
s0a = l0a.clone();
s1i = l6i;
s2i = l6i;
s3i = l8i;
s2i = s2i.wrapping_add(s3i);
s3i = l6i;
s4i = 2i32;
s5i = l8i;
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_add(s4i);
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l6i = s0i;
s0a = l0a.clone();
s1i = l5i;
s2i = l8i;
s1i = s1i.wrapping_sub(s2i);
s2i = l5i;
s3i = l5i;
s4i = l8i;
s3i = s3i.wrapping_add(s4i);
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l7i;
s2i = 2i32;
s3i = l8i;
s2i = s2i.wrapping_mul(s3i);
s1i = s1i.wrapping_sub(s2i);
s2i = l7i;
s3i = l8i;
s2i = s2i.wrapping_sub(s3i);
s3i = l7i;
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l7i = s0i;
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l5i;
s3i = l7i;
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0i = l1i;
l9i = s0i;
s0i = l9i;
l10i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l11i = s0i;
s0i = l11i;
l12i = s0i;
pc = 147; continue 'run;
}
147 => {
s0i = l10i;
s1i = l11i;
if s0i > s1i { pc = 194; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = l3a.clone();
s1a = l0a.clone();
s2i = l10i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s1i = s0i; 
l13i = s1i;
if s0i > 0 { pc = 194; continue 'run; }
pc = 172; continue 'run;
}
172 => {
s0i = l13i;
if s0i != 0 { pc = 188; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l0a.clone();
s1i = l9i;
l9i = l9i.wrapping_add(1i32);
s2i = l10i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 188; continue 'run;
}
188 => {
l10i = l10i.wrapping_add(1i32);
pc = 147; continue 'run;
}
194 => {
s0i = l11i;
s1i = l10i;
if s0i < s1i { pc = 241; continue 'run; }
pc = 201; continue 'run;
}
201 => {
s0a = l3a.clone();
s1a = l0a.clone();
s2i = l11i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l8a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s1i = s0i; 
l13i = s1i;
if s0i < 0 { pc = 241; continue 'run; }
pc = 219; continue 'run;
}
219 => {
s0i = l13i;
if s0i != 0 { pc = 235; continue 'run; }
pc = 224; continue 'run;
}
224 => {
s0a = l0a.clone();
s1i = l11i;
s2i = l12i;
l12i = l12i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 235; continue 'run;
}
235 => {
l11i = l11i.wrapping_add(-1i32);
pc = 194; continue 'run;
}
241 => {
s0i = l10i;
s1i = l11i;
if s0i <= s1i { pc = 251; continue 'run; }
pc = 248; continue 'run;
}
248 => {
pc = 268; continue 'run;
}
251 => {
s0a = l0a.clone();
s1i = l10i;
l10i = l10i.wrapping_add(1i32);
s2i = l11i;
l11i = l11i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 147; continue 'run;
}
268 => {
s0i = l9i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
s1i = l10i;
s2i = l9i;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l13i = s0i;
s0a = l0a.clone();
s1i = l1i;
s2i = l10i;
s3i = l13i;
s2i = s2i.wrapping_sub(s3i);
s3i = l13i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
s0i = l12i;
s1i = l11i;
s0i = s0i.wrapping_sub(s1i);
s1i = l2i;
s2i = l12i;
s1i = s1i.wrapping_sub(s2i);
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l13i = s0i;
s0a = l0a.clone();
s1i = l10i;
s2i = l2i;
s3i = l13i;
s2i = s2i.wrapping_sub(s3i);
s3i = l13i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
s0i = l10i;
s1i = l9i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l13i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 344; continue 'run; }
pc = 334; continue 'run;
}
334 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l1i;
s3i = l13i;
s2i = s2i.wrapping_add(s3i);
s3a = l3a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m23, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 344; continue 'run;
}
344 => {
s0i = l12i;
s1i = l11i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l13i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 366; continue 'run; }
pc = 356; continue 'run;
}
356 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l13i;
s1i = s1i.wrapping_sub(s2i);
s2i = l2i;
s3a = l3a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m23, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 366; continue 'run;
}
366 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l0a.clone();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l0a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l0a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l6i = s0i;
s0i = l4i;
if s0i >= 0 { pc = 75; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0i = l6i;
if s0i >= 0 { pc = 62; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0i = l2i;
pc = 94; continue 'run;
}
62 => {
s0i = l5i;
if s0i >= 0 { pc = 71; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = l3i;
pc = 94; continue 'run;
}
71 => {
s0i = l1i;
pc = 94; continue 'run;
}
75 => {
s0i = l6i;
if s0i <= 0 { pc = 84; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0i = l2i;
pc = 94; continue 'run;
}
84 => {
s0i = l5i;
if s0i <= 0 { pc = 93; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0i = l3i;
pc = 94; continue 'run;
}
93 => {
s0i = l1i;
pc = 94; continue 'run;
}
94 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l3i;
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i >= s1i { pc = 82; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = l3i;
l4i = s0i;
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l5i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l5i;
s1i = l2i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l0a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i >= 0 { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = l5i;
l4i = s0i;
pc = 46; continue 'run;
}
46 => {
l5i = l5i.wrapping_add(1i32);
pc = 17; continue 'run;
}
52 => {
s0i = l4i;
s1i = l3i;
if s0i == s1i { pc = 76; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1i = l3i;
s2a = l0a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1i = l4i;
s2a = l5a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 76; continue 'run;
}
76 => {
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
82 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0i = l3i;
s1i = 16i32;
if s0i >= s1i { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m28, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
17 => {
s0i = l1i;
s1i = l3i;
s2i = 2i32;
s1i = rt.idiv(s1i, s2i)?;
s0i = s0i.wrapping_add(s1i);
l4i = s0i;
s0i = l1i;
l5i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l6i = s0i;
s0i = l3i;
s1i = 128i32;
if s0i <= s1i { pc = 103; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = l3i;
s1i = 8i32;
s0i = rt.idiv(s0i, s1i)?;
l7i = s0i;
s0a = l0a.clone();
s1i = l5i;
s2i = l5i;
s3i = l7i;
s2i = s2i.wrapping_add(s3i);
s3i = l5i;
s4i = 2i32;
s5i = l7i;
s4i = s4i.wrapping_mul(s5i);
s3i = s3i.wrapping_add(s4i);
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m27, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l4i;
s2i = l7i;
s1i = s1i.wrapping_sub(s2i);
s2i = l4i;
s3i = l4i;
s4i = l7i;
s3i = s3i.wrapping_add(s4i);
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m27, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l6i;
s2i = 2i32;
s3i = l7i;
s2i = s2i.wrapping_mul(s3i);
s1i = s1i.wrapping_sub(s2i);
s2i = l6i;
s3i = l7i;
s2i = s2i.wrapping_sub(s3i);
s3i = l6i;
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m27, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l6i = s0i;
pc = 103; continue 'run;
}
103 => {
s0a = l0a.clone();
s1i = l5i;
s2i = l4i;
s3i = l6i;
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m27, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0i = l1i;
l8i = s0i;
s0i = l8i;
l9i = s0i;
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l10i = s0i;
s0i = l10i;
l11i = s0i;
pc = 137; continue 'run;
}
137 => {
s0i = l9i;
s1i = l10i;
if s0i > s1i { pc = 186; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0a = l0a.clone();
s1i = l9i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = s0i; 
l12i = s1i;
if s0i > 0 { pc = 186; continue 'run; }
pc = 164; continue 'run;
}
164 => {
s0i = l12i;
if s0i != 0 { pc = 180; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = l0a.clone();
s1i = l8i;
l8i = l8i.wrapping_add(1i32);
s2i = l9i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 180; continue 'run;
}
180 => {
l9i = l9i.wrapping_add(1i32);
pc = 137; continue 'run;
}
186 => {
s0i = l10i;
s1i = l9i;
if s0i < s1i { pc = 235; continue 'run; }
pc = 193; continue 'run;
}
193 => {
s0a = l0a.clone();
s1i = l10i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = s0i; 
l12i = s1i;
if s0i < 0 { pc = 235; continue 'run; }
pc = 213; continue 'run;
}
213 => {
s0i = l12i;
if s0i != 0 { pc = 229; continue 'run; }
pc = 218; continue 'run;
}
218 => {
s0a = l0a.clone();
s1i = l10i;
s2i = l11i;
l11i = l11i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 229; continue 'run;
}
229 => {
l10i = l10i.wrapping_add(-1i32);
pc = 186; continue 'run;
}
235 => {
s0i = l9i;
s1i = l10i;
if s0i <= s1i { pc = 245; continue 'run; }
pc = 242; continue 'run;
}
242 => {
pc = 262; continue 'run;
}
245 => {
s0a = l0a.clone();
s1i = l9i;
l9i = l9i.wrapping_add(1i32);
s2i = l10i;
l10i = l10i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 137; continue 'run;
}
262 => {
s0i = l8i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
s1i = l9i;
s2i = l8i;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l12i = s0i;
s0a = l0a.clone();
s1i = l1i;
s2i = l9i;
s3i = l12i;
s2i = s2i.wrapping_sub(s3i);
s3i = l12i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
s0i = l11i;
s1i = l10i;
s0i = s0i.wrapping_sub(s1i);
s1i = l2i;
s2i = l11i;
s1i = s1i.wrapping_sub(s2i);
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l12i = s0i;
s0a = l0a.clone();
s1i = l9i;
s2i = l2i;
s3i = l12i;
s2i = s2i.wrapping_sub(s3i);
s3i = l12i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
s0i = l9i;
s1i = l8i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l12i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 337; continue 'run; }
pc = 328; continue 'run;
}
328 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l1i;
s3i = l12i;
s2i = s2i.wrapping_add(s3i);
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m30, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 337; continue 'run;
}
337 => {
s0i = l11i;
s1i = l10i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l12i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 358; continue 'run; }
pc = 349; continue 'run;
}
349 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l12i;
s1i = s1i.wrapping_sub(s2i);
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m30, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 358; continue 'run;
}
358 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m30, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m50, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m23, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
s3a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m52, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m60, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m63(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
s3a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m62, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m78(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "DEFAULT_EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectArrays$ArrayHashStrategy")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m11_library_fastutil::c10503::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "HASH_STRATEGY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectArrays",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newArray", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "forceCapacity", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "setLength", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "fill", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;TK;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fill", descriptor: "([Ljava/lang/Object;IILjava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IITK;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;)Z"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "ensureFromTo", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureOffsetLength", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "ensureSameLength", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getPool", descriptor: "()Ljava/util/concurrent/ForkJoinPool;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;III)V", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;III)V"), annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([Ljava/lang/Object;IIILjava/util/Comparator;)I", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;IIILjava/util/Comparator<TK;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([Ljava/lang/Object;III)I", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;III)I"), annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "med3Indirect", descriptor: "([I[Ljava/lang/Object;III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([I[TK;III)I"), annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([I[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;III)I"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;III)V"), annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)V", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;II[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;[Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([Ljava/lang/Object;)V", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)V", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)V", is_static: true, code: Some(m63 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([Ljava/lang/Object;IILjava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IITK;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;TK;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([Ljava/lang/Object;IILjava/lang/Object;Ljava/util/Comparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IITK;Ljava/util/Comparator<TK;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;Ljava/util/Comparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;TK;Ljava/util/Comparator<TK;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([Ljava/lang/Object;IILjava/util/Random;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Random;)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([Ljava/lang/Object;Ljava/util/Random;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Random;)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "([Ljava/lang/Object;IIILjava/util/Comparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "([Ljava/lang/Object;III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "([I[Ljava/lang/Object;III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;III)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$500", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;III)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m78 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ARRAY", descriptor: "[Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_EMPTY_ARRAY", descriptor: "[Ljava/lang/Object;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_QUICKSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(8192)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_MEDIAN_OF_9", descriptor: "I", is_static: true, constant: Some(Constant::Int(128)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MERGESORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_STRATEGY", descriptor: "Lit/unimi/dsi/fastutil/Hash$Strategy;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
