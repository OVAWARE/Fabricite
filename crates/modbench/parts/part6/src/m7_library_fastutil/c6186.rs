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
rt.invoke(Call::Special, "java/util/AbstractCollection", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 5; continue 'run;
}
5 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 5; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
26 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 5; continue 'run;
}
5 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 5; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "remove", "()V", &[Value::R(s0a.clone())])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
32 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7356::m7"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7356::m8"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7356::m9"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = l2i;
s0a = rt.new_array(b'I', s0i)?;
l1a = s0a.take();
pc = 28; continue 'run;
}
16 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l2i;
if s0i >= s1i { pc = 28; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l1a = s0a.take();
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/ints/IntIterators").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7417::m5"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/ints/IntArrays", "EMPTY_ARRAY", "[I")?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0i = l1i;
s0a = rt.new_array(b'I', s0i)?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/ints/IntIterators").and_then(|()| rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7417::m5"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "toArray", "([I)[I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7398::m5"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(calcite_modkit::linked!("m7_library_fastutil::c7356::m18"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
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
s0i = 0i32;
l2i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "add", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 9; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 1i32;
l2i = s0i;
pc = 9; continue 'run;
}
36 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntCollection"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/ints/IntCollection")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "addAll", "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "java/util/AbstractCollection", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 31; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "contains", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 7; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
31 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntCollection"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/ints/IntCollection")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "containsAll", "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "java/util/AbstractCollection", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
let mut l3a: Ref = None;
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
s0i = 0i32;
l2i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "rem", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 9; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 1i32;
l2i = s0i;
pc = 9; continue 'run;
}
36 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntCollection"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/ints/IntCollection")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "removeAll", "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "java/util/AbstractCollection", "removeAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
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
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 42; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntCollection", "contains", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 7; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l3a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "remove", "()V", &[Value::R(s0a.clone())])?;
s0i = 1i32;
l2i = s0i;
pc = 7; continue 'run;
}
42 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntCollection"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/ints/IntCollection")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "retainAll", "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "java/util/AbstractCollection", "retainAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "iterator", "()Lit/unimi/dsi/fastutil/ints/IntIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = 1i32;
l5i = s0i;
s0a = l1a.clone();
s1a = Some(rt.intern("{"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 74; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0i = l5i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 0i32;
l5i = s0i;
pc = 53; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 53; continue 'run;
}
53 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntIterator", "nextInt", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0a = l1a.clone();
s1i = l4i;
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(I)Ljava/lang/String;", &[Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
74 => {
s0a = l1a.clone();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/AbstractIntCollection", "add", "(Ljava/lang/Integer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/AbstractIntCollection",
    super_name: "java/util/AbstractCollection",
    interfaces: &["it/unimi/dsi/fastutil/ints/IntCollection"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(I)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(I)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rem", descriptor: "(I)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Integer;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([I)[I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntArray", descriptor: "()[I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntArray", descriptor: "([I)[I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntConsumer;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntPredicate;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<+Ljava/lang/Integer;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntCollection;)Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("Ljava/util/AbstractCollection<Ljava/lang/Integer;>;Lit/unimi/dsi/fastutil/ints/IntCollection;"), annotations: &[] },
    record: &[],
};
