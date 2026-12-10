#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = l3i;
rt.enter(crate::m7_library_fastutil::c4737::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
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
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "ensureRestrictedIndex", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0f = rt.array_load(&s0a, s1i)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m7_library_fastutil::c5838::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5839::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s0a)?.i();
s1i = l2i;
if s0i != s1i { pc = 29; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s0a)?.i();
s1i = l3i;
if s0i != s1i { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
29 => {
s0i = l3i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
41 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s0a)?.i();
l4i = s0i;
s0i = l2i;
l5i = s0i;
pc = 50; continue 'run;
}
50 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 85; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s0f = rt.array_load(&s0a, s1i)?.f();
s1a = l1a.clone();
s2i = l5i;
l5i = l5i.wrapping_add(1i32);
s1f = rt.array_load(&s1a, s2i)?.f();
s0i = if s0f > s1f { 1 } else if s0f == s1f { 0 } else if s0f < s1f { -1 } else { -1 };
if s0i == 0 { pc = 50; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
85 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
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
if s0i == 0 { pc = 48; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2i = 0i32;
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "contentsEquals", "([FII)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
48 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList"));
if s0i == 0 { pc = 77; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.enter(crate::m7_library_fastutil::c5840::m1, &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s2a)?.i();
s3a = l2a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s3a)?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "contentsEquals", "([FII)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
77 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c4742::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4f: f32 = 0f32;
let mut l5f: f32 = 0f32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s0a)?.i();
s1i = l2i;
if s0i != s1i { pc = 29; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s0a)?.i();
s1i = l3i;
if s0i != s1i { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
29 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s0a)?.i();
l7i = s0i;
s0i = l2i;
l8i = s0i;
pc = 38; continue 'run;
}
38 => {
s0i = l7i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 96; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = l7i;
s1i = l3i;
if s0i >= s1i { pc = 96; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l7i;
s0f = rt.array_load(&s0a, s1i)?.f();
l4f = s0f;
s0a = l1a.clone();
s1i = l8i;
s0f = rt.array_load(&s0a, s1i)?.f();
l5f = s0f;
s0f = l4f;
s1f = l5f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "compare", "(FF)I", &[Value::F(s0f), Value::F(s1f)])?.i();
s1i = s0i; 
l6i = s1i;
if s0i == 0 { pc = 87; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0i = l6i;
return Ok(Value::I(s0i));
}
87 => {
l7i = l7i.wrapping_add(1i32);
l8i = l8i.wrapping_add(1i32);
pc = 38; continue 'run;
}
96 => {
s0i = l7i;
s1i = l3i;
if s0i >= s1i { pc = 106; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0i = -1i32;
pc = 120; continue 'run;
}
106 => {
s0i = l7i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s1a)?.i();
if s0i >= s1i { pc = 119; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0i = 1i32;
pc = 120; continue 'run;
}
119 => {
s0i = 0i32;
pc = 120; continue 'run;
}
120 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2i = 0i32;
s3a = l2a.clone();
s3i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "contentsCompareTo", "([FII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.enter(crate::m7_library_fastutil::c5840::m1, &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s2a)?.i();
s3a = l2a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s3a)?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "contentsCompareTo", "([FII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
return Ok(Value::I(s0i));
}
55 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m7_library_fastutil::c4742::m26, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "spliterator", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "listIterator", "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/List")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "compareTo", "(Ljava/util/List;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList",
    super_name: "it/unimi/dsi/fastutil/floats/AbstractFloatList$FloatRandomAccessSubList",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList;II)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getParentArray", descriptor: "()[F", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "(I)F", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentsEquals", descriptor: "([FII)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contentsCompareTo", descriptor: "([FII)I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/util/List;)I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/List<+Ljava/lang/Float;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-3185226345314976296)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
