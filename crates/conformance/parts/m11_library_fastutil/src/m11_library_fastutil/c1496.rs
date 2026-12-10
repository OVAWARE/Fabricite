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
s0a = rt.new_array(b'B', s0i)?;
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
s0a = rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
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
rt.init("it/unimi/dsi/fastutil/Arrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c4::m2, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?;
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l0a.clone();
s1i = l1i;
s0i = rt.array_load(&s0a, s1i)?.i();
l3i = s0i;
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s3i = l2i;
s2i = rt.array_load(&s2a, s3i)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = l2i;
s2i = l3i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
let mut s1i: i32 = 0i32;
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
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l0a.clone();
s3i = l2i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
l5i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l1i;
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l0a.clone();
s3i = l3i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
l6i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
s2i = l2i;
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l0a.clone();
s3i = l3i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l0a.clone();
s3i = l5i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
s0i = rt.array_load(&s0a, s1i)?.i();
l6i = s0i;
s0a = l0a.clone();
s1i = l4i;
s2a = l0a.clone();
s3i = l5i;
s2i = rt.array_load(&s2a, s3i)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = l5i;
s2i = l6i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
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
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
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
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0i = l4i;
l6i = s0i;
s0a = l0a.clone();
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
l7i = s0i;
pc = 30; continue 'run;
}
30 => {
s0a = l3a.clone();
s1i = l5i;
s2i = l7i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
if s0i >= 0 { pc = 77; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l7i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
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
s0i = rt.array_load(&s0a, s1i)?.i();
l7i = s0i;
pc = 30; continue 'run;
}
77 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l5i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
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
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m20, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
s0i = rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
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
s0i = rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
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
s0i = rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l7i = s0i;
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l5i;
s3i = l7i;
s4a = l3a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m19, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())]))?.i();
l5i = s0i;
s0a = l0a.clone();
s1i = l5i;
s0i = rt.array_load(&s0a, s1i)?.i();
l8i = s0i;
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
s1i = rt.array_load(&s1a, s2i)?.i();
s2i = l8i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
s1i = rt.array_load(&s1a, s2i)?.i();
s2i = l8i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m17, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m18, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
pc = 366; continue 'run;
}
366 => {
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
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([BII)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m22, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m51, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m21, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([BI)[B", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
s0a = l4a.clone();
s1i = l6i;
s2i = l2i;
s3a = l3a.clone();
s4a = l0a.clone();
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
s0a = l3a.clone();
s1a = l4a.clone();
s2i = l6i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l4a.clone();
s3i = l6i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
s1i = rt.array_load(&s1a, s2i)?.i();
s2a = l4a.clone();
s3i = l9i;
s2i = rt.array_load(&s2a, s3i)?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
if s0i > 0 { pc = 154; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0a = l0a.clone();
s1i = l7i;
s2a = l4a.clone();
s3i = l8i;
l8i = l8i.wrapping_add(1i32);
s2i = rt.array_load(&s2a, s3i)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 166; continue 'run;
}
154 => {
s0a = l0a.clone();
s1i = l7i;
s2a = l4a.clone();
s3i = l9i;
l9i = l9i.wrapping_add(1i32);
s2i = rt.array_load(&s2a, s3i)?.i();
rt.array_store(&s0a, s1i, Value::I(s2i))?;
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
s4a = rt.check_cast(s4a.take(), "[B")?;
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m56, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone())]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m49, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m57, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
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
rt.init("it/unimi/dsi/fastutil/bytes/ByteArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c1496::m61, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_array(b'B', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/bytes/ByteArrays", "EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'B', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/bytes/ByteArrays", "DEFAULT_EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/bytes/ByteArrays$Segment")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4i = -1i32;
rt.enter(crate::m11_library_fastutil::c1495::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("it/unimi/dsi/fastutil/bytes/ByteArrays", "POISON_PILL", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/bytes/ByteArrays$ArrayHashStrategy")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m11_library_fastutil::c1490::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/bytes/ByteArrays", "HASH_STRATEGY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/bytes/ByteArrays",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forceCapacity", descriptor: "([BII)[B", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([BI)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([BII)[B", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([BI)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([BII)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "([BI)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLength", descriptor: "([BI)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([BII)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fill", descriptor: "([BB)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fill", descriptor: "([BIIB)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "([B[B)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "ensureFromTo", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureOffsetLength", descriptor: "([BII)V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureSameLength", descriptor: "([B[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPool", descriptor: "()Ljava/util/concurrent/ForkJoinPool;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([BII)V", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([BIII)V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([BIIILit/unimi/dsi/fastutil/bytes/ByteComparator;)I", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([BLit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([BLit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3Indirect", descriptor: "([I[BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([B[BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([B[BIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([B[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([B[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([BII)V", is_static: true, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([B)V", is_static: true, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([BLit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m52 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([BII[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;[B)V", is_static: true, code: Some(m56 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m57 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([BLit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([BII)V", is_static: true, code: Some(m59 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([BIILit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m61 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([BLit/unimi/dsi/fastutil/bytes/ByteComparator;)V", is_static: true, code: Some(m62 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([BIIB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([BIIBLit/unimi/dsi/fastutil/bytes/ByteComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([BBLit/unimi/dsi/fastutil/bytes/ByteComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[BZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[BIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[BIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[BZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([B[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([B[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[B[BZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[B[BIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([[BIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[B)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([BIILjava/util/Random;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([BLjava/util/Random;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([B)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([BII)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "([BIIILit/unimi/dsi/fastutil/bytes/ByteComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "([BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "([I[BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "([B[BIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "([B[BII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$500", descriptor: "([B[BIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$1", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[B[B)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSortIndirect$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[B[IZ[I)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[B)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ARRAY", descriptor: "[B", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_EMPTY_ARRAY", descriptor: "[B", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_QUICKSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(8192)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_MEDIAN_OF_9", descriptor: "I", is_static: true, constant: Some(Constant::Int(128)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MERGESORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_BITS", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_MASK", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGITS_PER_ELEMENT", descriptor: "I", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC_SMALL", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_RADIXSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIX_SORT_MIN_THRESHOLD", descriptor: "I", is_static: true, constant: Some(Constant::Int(1000)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "POISON_PILL", descriptor: "Lit/unimi/dsi/fastutil/bytes/ByteArrays$Segment;", is_static: true, constant: None, meta: Meta { access: 0x1c, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_STRATEGY", descriptor: "Lit/unimi/dsi/fastutil/Hash$Strategy;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lit/unimi/dsi/fastutil/Hash$Strategy<[B>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
