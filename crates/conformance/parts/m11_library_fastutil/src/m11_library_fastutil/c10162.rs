#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c9106::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "EMPTY_ARRAY", "[Ljava/lang/Object;")?.r();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("it/unimi/dsi/fastutil/objects/ObjectArrays", "EMPTY_ARRAY", "[Ljava/lang/Object;")?.r();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "entries", "Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet;", &s0a)?.r();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$EntrySet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = None;
rt.enter(crate::m11_library_fastutil::c10154::m11, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "entries", &s0a, Value::R(s1a.clone()))?;
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "entries", "Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 29; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
29 => {
s0i = -1i32;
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 34; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "defRetValue", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 33; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1i = l3i;
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
s1i = l3i;
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 15; continue 'run;
}
33 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s0a, Value::I(s1i))?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c10162::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = -1i32;
if s0i == s1i { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 1i32;
pc = 14; continue 'run;
}
13 => {
s0i = 0i32;
pc = 14; continue 'run;
}
14 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 29; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
29 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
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

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c10162::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1i = -1i32;
if s0i == s1i { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l3i;
s2a = l2a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 138; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0i = 2i32;
pc = 58; continue 'run;
}
52 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
pc = 58; continue 'run;
}
58 => {
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l4a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
if s0i != 0 { pc = 74; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = 2i32;
pc = 80; continue 'run;
}
74 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
pc = 80; continue 'run;
}
80 => {
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
l5a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l6i = s0i;
pc = 91; continue 'run;
}
91 => {
s0i = l6i;
l6i = l6i.wrapping_add(-1i32);
if s0i == 0 { pc = 126; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l4a.clone();
s1i = l6i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l6i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l5a.clone();
s1i = l6i;
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l6i;
s2a = rt.array_load(&s2a, s3i)?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 91; continue 'run;
}
126 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", &s0a, Value::R(s1a.clone()))?;
pc = 138; continue 'run;
}
138 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = l2a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "defRetValue", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m11_library_fastutil::c10162::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 16; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "defRetValue", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s4i = l4i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "keys", "Lit/unimi/dsi/fastutil/objects/ObjectSet;", &s0a)?.r();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = None;
rt.enter(crate::m11_library_fastutil::c10157::m10, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "keys", &s0a, Value::R(s1a.clone()))?;
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "keys", "Lit/unimi/dsi/fastutil/objects/ObjectSet;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "values", "Lit/unimi/dsi/fastutil/objects/ObjectCollection;", &s0a)?.r();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = None;
rt.enter(crate::m11_library_fastutil::c10161::m9, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "values", &s0a, Value::R(s1a.clone()))?;
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "values", "Lit/unimi/dsi/fastutil/objects/ObjectCollection;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l1a = s0a.take();
pc = 20; continue 'run;
}
11 => {
l2a = s0a.take();
s0a = rt.new_object("java/lang/InternalError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/InternalError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "keys", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = None;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "values", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/CloneNotSupportedException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l5i = s0i;
pc = 23; continue 'run;
}
23 => {
s0i = l4i;
s1i = l5i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeObject", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = l3a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeObject", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l4i = l4i.wrapping_add(1i32);
pc = 23; continue 'run;
}
52 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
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
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", &s1a, Value::R(s2a.clone()))?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", &s1a, Value::R(s2a.clone()))?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 33; continue 'run;
}
33 => {
s0i = l4i;
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 64; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
s1i = l4i;
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readObject", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l3a.clone();
s1i = l4i;
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/io/ObjectInputStream", "readObject", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l4i = l4i.wrapping_add(1i32);
pc = 33; continue 'run;
}
64 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "object2ObjectEntrySet", "()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "values", "()Lit/unimi/dsi/fastutil/objects/ObjectCollection;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "keySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "clone", "()Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(crate::m11_library_fastutil::c10162::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap",
    super_name: "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap",
    interfaces: &["java/io/Serializable", "java/lang/Cloneable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectMap;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2ObjectMap<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<+TK;+TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "object2ObjectEntrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "findKey", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsValue", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectCollection;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeObject", descriptor: "(Ljava/io/ObjectOutputStream;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "object2ObjectEntrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;Ljava/lang/Object;)I", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "key", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "value", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x4, signature: None, annotations: &[] } }, FieldInfo { name: "entries", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: Some("Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "keys", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: Some("Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] } }, FieldInfo { name: "values", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectCollection;", is_static: false, constant: None, meta: Meta { access: 0x84, signature: Some("Lit/unimi/dsi/fastutil/objects/ObjectCollection<TV;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lit/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap<TK;TV;>;Ljava/io/Serializable;Ljava/lang/Cloneable;"), annotations: &[] },
    record: &[],
};
