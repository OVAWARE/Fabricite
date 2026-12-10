#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0i = l1i;
s0a = rt.new_array(b'F', s0i)?;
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

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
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

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/Arrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c4::m2, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
s0f = rt.array_load(&s0a, s1i)?.f();
l3f = s0f;
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s3i = l2i;
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1i = l2i;
s2f = l3f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1f: f32 = 0f32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l0a.clone();
s3i = l2i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
l5i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l1i;
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l0a.clone();
s3i = l3i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
l6i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l2i;
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l0a.clone();
s3i = l3i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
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

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6f: f32 = 0f32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l0a.clone();
s3i = l5i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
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
s0f = rt.array_load(&s0a, s1i)?.f();
l6f = s0f;
s0a = l0a.clone();
s1i = l4i;
s2a = l0a.clone();
s3i = l5i;
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1i = l5i;
s2f = l6f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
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

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5f: f32 = 0f32;
let mut l6i: i32 = 0i32;
let mut l7f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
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
l4i = l4i.wrapping_add(1i32);
s0i = l4i;
s1i = l2i;
if s0i >= s1i { pc = 86; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l4i;
s0f = rt.array_load(&s0a, s1i)?.f();
l5f = s0f;
s0i = l4i;
l6i = s0i;
s0a = l0a.clone();
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
l7f = s0f;
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
s1f = l5f;
s2f = l7f;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
if s0i >= 0 { pc = 77; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s1i = l6i;
s2f = l7f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0i = l1i;
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 63; continue 'run; }
pc = 57; continue 'run;
}
57 => {
l6i = l6i.wrapping_add(-1i32);
pc = 77; continue 'run;
}
63 => {
s0a = l0a.clone();
l6i = l6i.wrapping_add(-1i32);
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
l7f = s0f;
pc = 30; continue 'run;
}
77 => {
s0a = l0a.clone();
s1i = l6i;
s2f = l5f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 3; continue 'run;
}
86 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l8f: f32 = 0f32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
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
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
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
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l7i = s0i;
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l5i;
s3i = l7i;
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l5i;
s0f = rt.array_load(&s0a, s1i)?.f();
l8f = s0f;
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
s1f = rt.array_load(&s1a, s2i)?.f();
s2f = l8f;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
s1f = rt.array_load(&s1a, s2i)?.f();
s2f = l8f;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 366; continue 'run;
}
366 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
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
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l0a.clone();
s2i = l2i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l1i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l0a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l2i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l0a.clone();
s2i = l3i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
l6i = s0i;
s0i = l4i;
if s0i >= 0 { pc = 60; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = l6i;
if s0i >= 0 { pc = 47; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l2i;
pc = 79; continue 'run;
}
47 => {
s0i = l5i;
if s0i >= 0 { pc = 56; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = l3i;
pc = 79; continue 'run;
}
56 => {
s0i = l1i;
pc = 79; continue 'run;
}
60 => {
s0i = l6i;
if s0i <= 0 { pc = 69; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = l2i;
pc = 79; continue 'run;
}
69 => {
s0i = l5i;
if s0i <= 0 { pc = 78; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0i = l3i;
pc = 79; continue 'run;
}
78 => {
s0i = l1i;
pc = 79; continue 'run;
}
79 => {
return Ok(Value::I(s0i));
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
let mut l5f: f32 = 0f32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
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
if s0i >= s1i { pc = 77; continue 'run; }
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
if s0i >= s1i { pc = 47; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1i = l5i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l0a.clone();
s2i = l4i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
if s0i >= 0 { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = l5i;
l4i = s0i;
pc = 41; continue 'run;
}
41 => {
l5i = l5i.wrapping_add(1i32);
pc = 17; continue 'run;
}
47 => {
s0i = l4i;
s1i = l3i;
if s0i == s1i { pc = 71; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s1i = l3i;
s0f = rt.array_load(&s0a, s1i)?.f();
l5f = s0f;
s0a = l0a.clone();
s1i = l3i;
s2a = l0a.clone();
s3i = l4i;
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0a = l0a.clone();
s1i = l4i;
s2f = l5f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 71; continue 'run;
}
71 => {
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
77 => {
return Ok(Value::Void);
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
let mut l4f: f32 = 0f32;
let mut l5i: i32 = 0i32;
let mut l6f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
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
l3i = l3i.wrapping_add(1i32);
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 79; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l3i;
s0f = rt.array_load(&s0a, s1i)?.f();
l4f = s0f;
s0i = l3i;
l5i = s0i;
s0a = l0a.clone();
s1i = l5i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
l6f = s0f;
pc = 26; continue 'run;
}
26 => {
s0f = l4f;
s1f = l6f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
if s0i >= 0 { pc = 70; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l5i;
s2f = l6f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0i = l1i;
s1i = l5i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 56; continue 'run; }
pc = 50; continue 'run;
}
50 => {
l5i = l5i.wrapping_add(-1i32);
pc = 70; continue 'run;
}
56 => {
s0a = l0a.clone();
l5i = l5i.wrapping_add(-1i32);
s1i = l5i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
l6f = s0f;
pc = 26; continue 'run;
}
70 => {
s0a = l0a.clone();
s1i = l5i;
s2f = l4f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 2; continue 'run;
}
79 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l7f: f32 = 0f32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1f: f32 = 0f32;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m27, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l4i;
s2i = l7i;
s1i = s1i.wrapping_sub(s2i);
s2i = l4i;
s3i = l4i;
s4i = l7i;
s3i = s3i.wrapping_add(s4i);
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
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
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l6i = s0i;
pc = 103; continue 'run;
}
103 => {
s0a = l0a.clone();
s1i = l5i;
s2i = l4i;
s3i = l6i;
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m26, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l4i;
s0f = rt.array_load(&s0a, s1i)?.f();
l7f = s0f;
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
if s0i > s1i { pc = 181; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0a = l0a.clone();
s1i = l9i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1f = l7f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
s1i = s0i; 
l12i = s1i;
if s0i > 0 { pc = 181; continue 'run; }
pc = 159; continue 'run;
}
159 => {
s0i = l12i;
if s0i != 0 { pc = 175; continue 'run; }
pc = 164; continue 'run;
}
164 => {
s0a = l0a.clone();
s1i = l8i;
l8i = l8i.wrapping_add(1i32);
s2i = l9i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 175; continue 'run;
}
175 => {
l9i = l9i.wrapping_add(1i32);
pc = 137; continue 'run;
}
181 => {
s0i = l10i;
s1i = l9i;
if s0i < s1i { pc = 225; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0a = l0a.clone();
s1i = l10i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1f = l7f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
s1i = s0i; 
l12i = s1i;
if s0i < 0 { pc = 225; continue 'run; }
pc = 203; continue 'run;
}
203 => {
s0i = l12i;
if s0i != 0 { pc = 219; continue 'run; }
pc = 208; continue 'run;
}
208 => {
s0a = l0a.clone();
s1i = l10i;
s2i = l11i;
l11i = l11i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 219; continue 'run;
}
219 => {
l10i = l10i.wrapping_add(-1i32);
pc = 181; continue 'run;
}
225 => {
s0i = l9i;
s1i = l10i;
if s0i <= s1i { pc = 235; continue 'run; }
pc = 232; continue 'run;
}
232 => {
pc = 252; continue 'run;
}
235 => {
s0a = l0a.clone();
s1i = l9i;
l9i = l9i.wrapping_add(1i32);
s2i = l10i;
l10i = l10i.wrapping_add(-1i32);
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 137; continue 'run;
}
252 => {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
s0i = l9i;
s1i = l8i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l12i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 327; continue 'run; }
pc = 318; continue 'run;
}
318 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l1i;
s3i = l12i;
s2i = s2i.wrapping_add(s3i);
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m29, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 327; continue 'run;
}
327 => {
s0i = l11i;
s1i = l10i;
s0i = s0i.wrapping_sub(s1i);
s1i = s0i; 
l12i = s1i;
s1i = 1i32;
if s0i <= s1i { pc = 348; continue 'run; }
pc = 339; continue 'run;
}
339 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l12i;
s1i = s1i.wrapping_sub(s2i);
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m29, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 348; continue 'run;
}
348 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
s1i = 2000i32;
if s0i < s1i { pc = 18; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m69, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 24; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m29, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m52(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m51, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m53(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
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
if s0i >= s1i { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m28, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
19 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l5i = s0i;
s0a = l3a.clone();
s1i = l1i;
s2i = l5i;
s3a = l0a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m53, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
s0a = l3a.clone();
s1i = l5i;
s2i = l2i;
s3a = l0a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m53, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
s0a = l3a.clone();
s1i = l5i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l3a.clone();
s2i = l5i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
if s0i > 0 { pc = 78; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l3a.clone();
s1i = l1i;
s2a = l0a.clone();
s3i = l1i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
78 => {
s0i = l1i;
l6i = s0i;
s0i = l1i;
l7i = s0i;
s0i = l5i;
l8i = s0i;
pc = 88; continue 'run;
}
88 => {
s0i = l6i;
s1i = l2i;
if s0i >= s1i { pc = 152; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0i = l8i;
s1i = l2i;
if s0i >= s1i { pc = 121; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0i = l7i;
s1i = l5i;
if s0i >= s1i { pc = 135; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = l3a.clone();
s1i = l7i;
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l3a.clone();
s2i = l8i;
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
if s0i > 0 { pc = 135; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l0a.clone();
s1i = l6i;
s2a = l3a.clone();
s3i = l7i;
l7i = l7i.wrapping_add(1i32);
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 146; continue 'run;
}
135 => {
s0a = l0a.clone();
s1i = l6i;
s2a = l3a.clone();
s3i = l8i;
l8i = l8i.wrapping_add(1i32);
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 146; continue 'run;
}
146 => {
l6i = l6i.wrapping_add(1i32);
pc = 88; continue 'run;
}
152 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m54(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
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
s3a = None;
s3a = rt.check_cast(s3a.take(), "[F")?;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m53, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m56(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
s0i = l5i;
s1i = 16i32;
if s0i >= s1i { pc = 20; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m21, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
20 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 32; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([FI)[F", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
l6i = s0i;
s0a = l4a.clone();
s1i = l1i;
s2i = l6i;
s3a = l3a.clone();
s4a = l0a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
s0a = l4a.clone();
s1i = l6i;
s2i = l2i;
s3a = l3a.clone();
s4a = l0a.clone();
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
s0a = l3a.clone();
s1a = l4a.clone();
s2i = l6i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l4a.clone();
s3i = l6i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
if s0i > 0 { pc = 91; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l4a.clone();
s1i = l1i;
s2a = l0a.clone();
s3i = l1i;
s4i = l5i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
91 => {
s0i = l1i;
l7i = s0i;
s0i = l1i;
l8i = s0i;
s0i = l6i;
l9i = s0i;
pc = 101; continue 'run;
}
101 => {
s0i = l7i;
s1i = l2i;
if s0i >= s1i { pc = 172; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0i = l9i;
s1i = l2i;
if s0i >= s1i { pc = 139; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0i = l8i;
s1i = l6i;
if s0i >= s1i { pc = 154; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0a = l3a.clone();
s1a = l4a.clone();
s2i = l8i;
s1f = rt.array_load(&s1a, s2i)?.f();
s2a = l4a.clone();
s3i = l9i;
s2f = rt.array_load(&s2a, s3i)?.f();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatComparator", "compare", "(FF)I", &[Value::R(s0a.clone()), Value::F(s1f), Value::F(s2f)])?.i();
if s0i > 0 { pc = 154; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0a = l0a.clone();
s1i = l7i;
s2a = l4a.clone();
s3i = l8i;
l8i = l8i.wrapping_add(1i32);
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 166; continue 'run;
}
154 => {
s0a = l0a.clone();
s1i = l7i;
s2a = l4a.clone();
s3i = l9i;
l9i = l9i.wrapping_add(1i32);
s2f = rt.array_load(&s2a, s3i)?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 166; continue 'run;
}
166 => {
l7i = l7i.wrapping_add(1i32);
pc = 101; continue 'run;
}
172 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m57(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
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
s4a = None;
s4a = rt.check_cast(s4a.take(), "[F")?;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m59(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m54, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m60(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m59, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m61(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m57, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m62(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m61, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m67(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
l1i = s0i;
s0i = l1i;
if s0i < 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = l1i;
pc = 18; continue 'run;
}
13 => {
s0i = l1i;
s1i = 2147483647i32;
s0i = s0i ^ s1i;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m69(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14i: i32 = 0i32;
let mut l15i: i32 = 0i32;
let mut l16i: i32 = 0i32;
let mut l17i: i32 = 0i32;
let mut l18i: i32 = 0i32;
let mut l19i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l20i: i32 = 0i32;
let mut l21f: f32 = 0f32;
let mut l22f: f32 = 0f32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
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
s1i = 1024i32;
if s0i >= s1i { pc = 16; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m29, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
16 => {
s0i = 3i32;
l3i = s0i;
s0i = 766i32;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
s0i = 766i32;
s0a = rt.new_array(b'I', s0i)?;
l6a = s0a.take();
s0i = 766i32;
s0a = rt.new_array(b'I', s0i)?;
l7a = s0a.take();
s0i = 766i32;
s0a = rt.new_array(b'I', s0i)?;
l8a = s0a.take();
s0a = l6a.clone();
s1i = l5i;
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l7a.clone();
s1i = l5i;
s2i = l2i;
s3i = l1i;
s2i = s2i.wrapping_sub(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l8a.clone();
s1i = l5i;
l5i = l5i.wrapping_add(1i32);
s2i = 0i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = 256i32;
s0a = rt.new_array(b'I', s0i)?;
l9a = s0a.take();
s0i = 256i32;
s0a = rt.new_array(b'I', s0i)?;
l10a = s0a.take();
pc = 84; continue 'run;
}
84 => {
s0i = l5i;
if s0i <= 0 { pc = 447; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l6a.clone();
l5i = l5i.wrapping_add(-1i32);
s1i = l5i;
s0i = rt.array_load(&s0a, s1i)?.i();
l11i = s0i;
s0a = l7a.clone();
s1i = l5i;
s0i = rt.array_load(&s0a, s1i)?.i();
l12i = s0i;
s0a = l8a.clone();
s1i = l5i;
s0i = rt.array_load(&s0a, s1i)?.i();
l13i = s0i;
s0i = l13i;
s1i = 4i32;
s0i = rt.irem(s0i, s1i)?;
if s0i != 0 { pc = 126; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0i = 128i32;
pc = 127; continue 'run;
}
126 => {
s0i = 0i32;
pc = 127; continue 'run;
}
127 => {
l14i = s0i;
s0i = 3i32;
s1i = l13i;
s2i = 4i32;
s1i = rt.irem(s1i, s2i)?;
s0i = s0i.wrapping_sub(s1i);
s1i = 8i32;
s0i = s0i.wrapping_mul(s1i);
l15i = s0i;
s0i = l11i;
s1i = l12i;
s0i = s0i.wrapping_add(s1i);
l16i = s0i;
pc = 147; continue 'run;
}
147 => {
s0i = l16i;
l16i = l16i.wrapping_add(-1i32);
s1i = l11i;
if s0i == s1i { pc = 184; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = l9a.clone();
s1a = l0a.clone();
s2i = l16i;
s1f = rt.array_load(&s1a, s2i)?.f();
s1i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m67, &[Value::F(s1f)]))?.i();
s2i = l15i;
s1i = ((s1i as u32).wrapping_shr(s2i as u32)) as i32;
s2i = 255i32;
s1i = s1i & s2i;
s2i = l14i;
s1i = s1i ^ s2i;
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 147; continue 'run;
}
184 => {
s0i = -1i32;
l16i = s0i;
s0i = 0i32;
l17i = s0i;
s0i = l11i;
l18i = s0i;
pc = 194; continue 'run;
}
194 => {
s0i = l17i;
s1i = 256i32;
if s0i >= s1i { pc = 236; continue 'run; }
pc = 202; continue 'run;
}
202 => {
s0a = l9a.clone();
s1i = l17i;
s0i = rt.array_load(&s0a, s1i)?.i();
if s0i == 0 { pc = 214; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0i = l17i;
l16i = s0i;
pc = 214; continue 'run;
}
214 => {
s0a = l10a.clone();
s1i = l17i;
s2i = l18i;
s3a = l9a.clone();
s4i = l17i;
s3i = rt.array_load(&s3a, s4i)?.i();
s2i = s2i.wrapping_add(s3i);
s3i = s2i; 
l18i = s3i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
l17i = l17i.wrapping_add(1i32);
pc = 194; continue 'run;
}
236 => {
s0i = l11i;
s1i = l12i;
s0i = s0i.wrapping_add(s1i);
s1a = l9a.clone();
s2i = l16i;
s1i = rt.array_load(&s1a, s2i)?.i();
s0i = s0i.wrapping_sub(s1i);
l17i = s0i;
s0i = l11i;
l18i = s0i;
s0i = -1i32;
l19i = s0i;
pc = 256; continue 'run;
}
256 => {
s0i = l18i;
s1i = l17i;
if s0i > s1i { pc = 444; continue 'run; }
pc = 263; continue 'run;
}
263 => {
s0a = l0a.clone();
s1i = l18i;
s0f = rt.array_load(&s0a, s1i)?.f();
l21f = s0f;
s0f = l21f;
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m67, &[Value::F(s0f)]))?.i();
s1i = l15i;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
s1i = 255i32;
s0i = s0i & s1i;
s1i = l14i;
s0i = s0i ^ s1i;
l19i = s0i;
s0i = l18i;
s1i = l17i;
if s0i >= s1i { pc = 353; continue 'run; }
pc = 293; continue 'run;
}
293 => {
s0a = l10a.clone();
s1i = l19i;
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
{ let t0 = s0a.clone(); let t1 = s1i; let t2 = s2i; s0i = t2; s1a = t0.clone(); s2i = t1; s3i = t2; }
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1i = s0i; 
l20i = s1i;
s1i = l18i;
if s0i <= s1i { pc = 347; continue 'run; }
pc = 311; continue 'run;
}
311 => {
s0f = l21f;
l22f = s0f;
s0a = l0a.clone();
s1i = l20i;
s0f = rt.array_load(&s0a, s1i)?.f();
l21f = s0f;
s0a = l0a.clone();
s1i = l20i;
s2f = l22f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
s0f = l21f;
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m67, &[Value::F(s0f)]))?.i();
s1i = l15i;
s0i = ((s0i as u32).wrapping_shr(s1i as u32)) as i32;
s1i = 255i32;
s0i = s0i & s1i;
s1i = l14i;
s0i = s0i ^ s1i;
l19i = s0i;
pc = 293; continue 'run;
}
347 => {
s0a = l0a.clone();
s1i = l18i;
s2f = l21f;
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 353; continue 'run;
}
353 => {
s0i = l13i;
s1i = 3i32;
if s0i >= s1i { pc = 425; continue 'run; }
pc = 359; continue 'run;
}
359 => {
s0a = l9a.clone();
s1i = l19i;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 1i32;
if s0i <= s1i { pc = 425; continue 'run; }
pc = 368; continue 'run;
}
368 => {
s0a = l9a.clone();
s1i = l19i;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 1024i32;
if s0i >= s1i { pc = 396; continue 'run; }
pc = 379; continue 'run;
}
379 => {
s0a = l0a.clone();
s1i = l18i;
s2i = l18i;
s3a = l9a.clone();
s4i = l19i;
s3i = rt.array_load(&s3a, s4i)?.i();
s2i = s2i.wrapping_add(s3i);
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m29, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
pc = 425; continue 'run;
}
396 => {
s0a = l6a.clone();
s1i = l5i;
s2i = l18i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l7a.clone();
s1i = l5i;
s2a = l9a.clone();
s3i = l19i;
s2i = rt.array_load(&s2a, s3i)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l8a.clone();
s1i = l5i;
l5i = l5i.wrapping_add(1i32);
s2i = l13i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 425; continue 'run;
}
425 => {
s0i = l18i;
s1a = l9a.clone();
s2i = l19i;
s1i = rt.array_load(&s1a, s2i)?.i();
s0i = s0i.wrapping_add(s1i);
l18i = s0i;
s0a = l9a.clone();
s1i = l19i;
s2i = 0i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 256; continue 'run;
}
444 => {
pc = 84; continue 'run;
}
447 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m99(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_array(b'F', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatArrays", "EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'F', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatArrays", "DEFAULT_EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrays$Segment")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4i = -1i32;
rt.enter(crate::m7_library_fastutil::c5852::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatArrays", "POISON_PILL", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrays$ArrayHashStrategy")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m7_library_fastutil::c5847::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatArrays", "HASH_STRATEGY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatArrays",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forceCapacity", descriptor: "([FII)[F", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([FI)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([FII)[F", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([FI)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([FII)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "([FI)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLength", descriptor: "([FI)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([FII)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fill", descriptor: "([FF)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fill", descriptor: "([FIIF)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "([F[F)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "ensureFromTo", descriptor: "([FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureOffsetLength", descriptor: "([FII)V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureSameLength", descriptor: "([F[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPool", descriptor: "()Ljava/util/concurrent/ForkJoinPool;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([FII)V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([FIII)V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([FIIILit/unimi/dsi/fastutil/floats/FloatComparator;)I", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([FIII)I", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([FII)V", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([FII)V", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([FII)V", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3Indirect", descriptor: "([I[FIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([F[FIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([F[FIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([F[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([F[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([FII)V", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([F)V", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([FII[F)V", is_static: true, code: Some(m53 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([FII)V", is_static: true, code: Some(m54 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;[F)V", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([FII)V", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([F)V", is_static: true, code: Some(m60 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)V", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([FIIF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([FF)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([FIIFLit/unimi/dsi/fastutil/floats/FloatComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([FFLit/unimi/dsi/fastutil/floats/FloatComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fixFloat", descriptor: "(F)I", is_static: true, code: Some(m67 as MethodFn), subscribes: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([FII)V", is_static: true, code: Some(m69 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[FZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[FIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[FIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[FZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([F[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([F[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[F[FZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[F[FIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([[FIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([FIILjava/util/Random;)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([FLjava/util/Random;)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([F)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([FII)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "([FIIILit/unimi/dsi/fastutil/floats/FloatComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "([FIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "([I[FIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "([F[FIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "([F[FII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$500", descriptor: "([F[FIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$1", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[F[F)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSortIndirect$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[F[IZ[I)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[F)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m99 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ARRAY", descriptor: "[F", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_EMPTY_ARRAY", descriptor: "[F", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_QUICKSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(8192)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_MEDIAN_OF_9", descriptor: "I", is_static: true, constant: Some(Constant::Int(128)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MERGESORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_BITS", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_MASK", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGITS_PER_ELEMENT", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC_SMALL", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_RADIXSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIX_SORT_MIN_THRESHOLD", descriptor: "I", is_static: true, constant: Some(Constant::Int(2000)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "POISON_PILL", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatArrays$Segment;", is_static: true, constant: None, meta: Meta { access: 0x1c, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_STRATEGY", descriptor: "Lit/unimi/dsi/fastutil/Hash$Strategy;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lit/unimi/dsi/fastutil/Hash$Strategy<[F>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
