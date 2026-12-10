#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = s0i; 
l3i = s1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "defaultReturnValue", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 28; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
pc = 33; continue 'run;
}
32 => {
s0i = l2i;
pc = 33; continue 'run;
}
33 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l4i = s0i;
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "put", "(Ljava/lang/Object;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l5i = s0i;
s0i = l4i;
if s0i == 0 { pc = 37; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = l5i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
pc = 38; continue 'run;
}
37 => {
s0a = None;
pc = 38; continue 'run;
}
38 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1i = s0i; 
l3i = s1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "defaultReturnValue", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 30; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = l3i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
pc = 38; continue 'run;
}
37 => {
s0a = None;
pc = 38; continue 'run;
}
38 => {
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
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
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l4i = s0i;
s0i = l4i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "defaultReturnValue", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0i = l4i;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
pc = 41; continue 'run;
}
40 => {
s0a = l2a.clone();
pc = 41; continue 'run;
}
41 => {
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "removeInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
pc = 26; continue 'run;
}
25 => {
s0a = None;
pc = 26; continue 'run;
}
26 => {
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

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Special, "it/unimi/dsi/fastutil/Function", "andThen", "(Ljava/util/function/Function;)Ljava/util/function/Function;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ByteFunction", "getByte", "(Ljava/lang/Object;)B", Target::Mod { code: crate::m11_library_fastutil::c9927::m51, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;Ljava/lang/Object;)B", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/Byte2IntFunction", "get", "(B)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m50, descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;B)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ShortFunction", "getShort", "(Ljava/lang/Object;)S", Target::Mod { code: crate::m11_library_fastutil::c9927::m49, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;Ljava/lang/Object;)S", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/shorts/Short2IntFunction", "get", "(S)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m48, descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;S)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m47, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;Ljava/lang/Object;)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2IntFunction", "get", "(I)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m46, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;I)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2LongFunction", "getLong", "(Ljava/lang/Object;)J", Target::Mod { code: crate::m11_library_fastutil::c9927::m45, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;Ljava/lang/Object;)J", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/longs/Long2IntFunction", "get", "(J)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m44, descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;J)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2CharFunction", "getChar", "(Ljava/lang/Object;)C", Target::Mod { code: crate::m11_library_fastutil::c9927::m43, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2CharFunction;Ljava/lang/Object;)C", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/chars/Char2IntFunction", "get", "(C)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m42, descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;C)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2FloatFunction", "getFloat", "(Ljava/lang/Object;)F", Target::Mod { code: crate::m11_library_fastutil::c9927::m41, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;Ljava/lang/Object;)F", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/floats/Float2IntFunction", "get", "(F)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m40, descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;F)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2DoubleFunction", "getDouble", "(Ljava/lang/Object;)D", Target::Mod { code: crate::m11_library_fastutil::c9927::m39, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;Ljava/lang/Object;)D", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/doubles/Double2IntFunction", "get", "(D)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m38, descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;D)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c9927::m37, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m36, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ReferenceFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c9927::m35, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Reference2IntFunction", "getInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_fastutil::c9927::m34, descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;Ljava/lang/Object;)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "remove", "(Ljava/lang/Object;)Ljava/lang/Integer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Integer")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getOrDefault", "(Ljava/lang/Object;Ljava/lang/Integer;)Ljava/lang/Integer;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Integer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = rt.check_cast(s2a.take(), "java/lang/Integer")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "put", "(Ljava/lang/Object;Ljava/lang/Integer;)Ljava/lang/Integer;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Reference2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ReferenceFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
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
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/Double2ObjectFunction", "get", "(D)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::D(s2d)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0d = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2DoubleFunction", "get", "(I)D", &[Value::R(s0a.clone()), Value::I(s1i)])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/Float2ObjectFunction", "get", "(F)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::F(s2f)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2FloatFunction", "get", "(I)F", &[Value::R(s0a.clone()), Value::I(s1i)])?.f();
return Ok(Value::F(s0f));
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/Char2ObjectFunction", "get", "(C)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2CharFunction", "get", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/Long2ObjectFunction", "get", "(J)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::J(s2j)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2LongFunction", "get", "(I)J", &[Value::R(s0a.clone()), Value::I(s1i)])?.j();
return Ok(Value::J(s0j));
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
s0a = l0a.clone();
s1a = l1a.clone();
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
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2IntFunction", "get", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/shorts/Short2ObjectFunction", "get", "(S)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m49(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ShortFunction", "get", "(I)S", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/Byte2ObjectFunction", "get", "(B)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m51(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ByteFunction", "get", "(I)B", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2IntFunction",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/Function", "java/util/function/ToIntFunction"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "applyAsInt", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;I)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;I)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeInt", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Integer;)Ljava/lang/Integer;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Integer;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Integer;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "(I)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "()I", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/Function;)Ljava/util/function/Function;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-Ljava/lang/Integer;+TT;>;)Ljava/util/function/Function<TK;TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThenByte", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;)Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;)Lit/unimi/dsi/fastutil/objects/Object2ByteFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeByte", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;)Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenShort", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;)Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;)Lit/unimi/dsi/fastutil/objects/Object2ShortFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeShort", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;)Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/shorts/Short2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenInt", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeInt", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/Int2IntFunction;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/ints/Int2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenLong", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;)Lit/unimi/dsi/fastutil/objects/Object2LongFunction;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;)Lit/unimi/dsi/fastutil/objects/Object2LongFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeLong", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;)Lit/unimi/dsi/fastutil/longs/Long2IntFunction;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/longs/Long2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenChar", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2CharFunction;)Lit/unimi/dsi/fastutil/objects/Object2CharFunction;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2CharFunction;)Lit/unimi/dsi/fastutil/objects/Object2CharFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeChar", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;)Lit/unimi/dsi/fastutil/chars/Char2IntFunction;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/chars/Char2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenFloat", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;)Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;)Lit/unimi/dsi/fastutil/objects/Object2FloatFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeFloat", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;)Lit/unimi/dsi/fastutil/floats/Float2IntFunction;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/floats/Float2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenDouble", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;)Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;)Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeDouble", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;)Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/doubles/Double2IntFunction;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenObject", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TT;>;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<TK;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeObject", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TT;+TK;>;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenReference", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction;)Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction<+TT;>;)Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction<TK;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeReference", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Reference2IntFunction;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction<-TT;+TK;>;)Lit/unimi/dsi/fastutil/objects/Reference2IntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$composeReference$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;Ljava/lang/Object;)I", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenReference$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ReferenceFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeObject$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)I", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenObject$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;D)I", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;Ljava/lang/Object;)D", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;F)I", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2FloatFunction;Ljava/lang/Object;)F", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeChar$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;C)I", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenChar$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2CharFunction;Ljava/lang/Object;)C", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeLong$0", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;J)I", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenLong$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;Ljava/lang/Object;)J", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeInt$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;I)I", is_static: false, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenInt$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;Ljava/lang/Object;)I", is_static: false, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeShort$0", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;S)I", is_static: false, code: Some(m48 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenShort$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ShortFunction;Ljava/lang/Object;)S", is_static: false, code: Some(m49 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeByte$0", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;B)I", is_static: false, code: Some(m50 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenByte$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ByteFunction;Ljava/lang/Object;)B", is_static: false, code: Some(m51 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/Function<TK;Ljava/lang/Integer;>;Ljava/util/function/ToIntFunction<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
