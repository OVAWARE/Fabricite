#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 28; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l3a.clone();
pc = 33; continue 'run;
}
32 => {
s0a = l2a.clone();
pc = 33; continue 'run;
}
33 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l3i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0i = l4i;
if s0i == 0 { pc = 34; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l5a.clone();
pc = 35; continue 'run;
}
34 => {
s0a = None;
pc = 35; continue 'run;
}
35 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l3a.clone();
pc = 47; continue 'run;
}
46 => {
s0a = None;
pc = 47; continue 'run;
}
47 => {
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l4a.clone();
pc = 50; continue 'run;
}
49 => {
s0a = l2a.clone();
pc = 50; continue 'run;
}
50 => {
return Ok(Value::R(s0a.clone()));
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 35; continue 'run;
}
34 => {
s0a = None;
pc = 35; continue 'run;
}
35 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
if s0a.is_some() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
pc = 21; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
pc = 21; continue 'run;
}
21 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Special, "it/unimi/dsi/fastutil/Function", "compose", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ByteFunction", "get", "(I)B", Target::Mod { code: crate::m11_library_fastutil::c6988::m50, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;I)B", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/Byte2ObjectFunction", "get", "(B)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m49, descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;B)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ShortFunction", "get", "(I)S", Target::Mod { code: crate::m11_library_fastutil::c6988::m48, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;I)S", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/shorts/Short2ObjectFunction", "get", "(S)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m47, descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;S)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2IntFunction", "get", "(I)I", Target::Mod { code: crate::m11_library_fastutil::c6988::m46, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;I)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m45, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;I)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2LongFunction", "get", "(I)J", Target::Mod { code: crate::m11_library_fastutil::c6988::m44, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;I)J", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/longs/Long2ObjectFunction", "get", "(J)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m43, descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;J)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2CharFunction", "get", "(I)C", Target::Mod { code: crate::m11_library_fastutil::c6988::m42, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;I)C", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/chars/Char2ObjectFunction", "get", "(C)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m41, descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;C)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2FloatFunction", "get", "(I)F", Target::Mod { code: crate::m11_library_fastutil::c6988::m40, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;I)F", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("it/unimi/dsi/fastutil/floats/Float2ObjectFunction", "get", "(F)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m39, descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2IntFunction;F)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2DoubleFunction", "get", "(I)D", Target::Mod { code: crate::m11_library_fastutil::c6988::m38, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;I)D", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/doubles/Double2ObjectFunction", "get", "(D)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m37, descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;D)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m36, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;I)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m35, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ReferenceFunction", "get", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m34, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;I)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Reference2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c6988::m33, descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2IntFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "put", "(Ljava/lang/Integer;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Reference2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ReferenceFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2d = args.get(2).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2d = l2d;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/Double2IntFunction", "get", "(D)I", &[Value::R(s1a.clone()), Value::D(s2d)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0d = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2DoubleFunction", "getDouble", "(Ljava/lang/Object;)D", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2f = args.get(2).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2f = l2f;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/Float2IntFunction", "get", "(F)I", &[Value::R(s1a.clone()), Value::F(s2f)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2FloatFunction", "getFloat", "(Ljava/lang/Object;)F", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/Char2IntFunction", "get", "(C)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2CharFunction", "getChar", "(Ljava/lang/Object;)C", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2j = l2j;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/Long2IntFunction", "get", "(J)I", &[Value::R(s1a.clone()), Value::J(s2j)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2LongFunction", "getLong", "(Ljava/lang/Object;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2IntFunction", "get", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/shorts/Short2IntFunction", "get", "(S)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m48(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ShortFunction", "getShort", "(Ljava/lang/Object;)S", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/Byte2IntFunction", "get", "(B)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m50(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ByteFunction", "getByte", "(Ljava/lang/Object;)B", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/Int2ObjectFunction",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/Function", "java/util/function/IntFunction"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "apply", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(I)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Integer;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Integer;TV;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TV;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(I)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "compose", descriptor: "(Ljava/util/function/Function;)Ljava/util/function/Function;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+Ljava/lang/Integer;>;)Ljava/util/function/Function<TT;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThenByte", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;)Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeByte", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;)Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;)Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenShort", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;)Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeShort", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;)Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;)Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenInt", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;)Lit/unimi/dsi/fastutil/ints/Int2IntFunction;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeInt", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenLong", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;)Lit/unimi/dsi/fastutil/ints/Int2LongFunction;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2LongFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2LongFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeLong", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;)Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;)Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenChar", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;)Lit/unimi/dsi/fastutil/ints/Int2CharFunction;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2CharFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2CharFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeChar", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;)Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;)Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenFloat", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;)Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeFloat", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2IntFunction;)Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/floats/Float2IntFunction;)Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenDouble", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;)Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeDouble", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;)Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;)Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenObject", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TV;+TT;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeObject", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<-TT;>;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<TT;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenReference", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;)Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction<-TV;+TT;>;)Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeReference", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2IntFunction;)Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Reference2IntFunction<-TT;>;)Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction<TT;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$composeReference$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2IntFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenReference$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;I)Ljava/lang/Object;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeObject$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenObject$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;I)Ljava/lang/Object;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;D)Ljava/lang/Object;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;I)D", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2IntFunction;F)Ljava/lang/Object;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;I)F", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeChar$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;C)Ljava/lang/Object;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenChar$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;I)C", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeLong$0", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;J)Ljava/lang/Object;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenLong$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;I)J", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeInt$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;I)Ljava/lang/Object;", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenInt$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;I)I", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeShort$0", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;S)Ljava/lang/Object;", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenShort$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;I)S", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeByte$0", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;B)Ljava/lang/Object;", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenByte$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;I)B", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/Function<Ljava/lang/Integer;TV;>;Ljava/util/function/IntFunction<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
