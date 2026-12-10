#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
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

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = s0a.clone(); 
l3a = s1a.take();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 28; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ByteFunction", "getByte", "(Ljava/lang/Object;)B", Target::Mod { code: crate::m11_library_fastutil::c10163::m41, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;Ljava/lang/Object;)B", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/Byte2ObjectFunction", "get", "(B)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m40, descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;B)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ShortFunction", "getShort", "(Ljava/lang/Object;)S", Target::Mod { code: crate::m11_library_fastutil::c10163::m39, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;Ljava/lang/Object;)S", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("it/unimi/dsi/fastutil/shorts/Short2ObjectFunction", "get", "(S)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m38, descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;S)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_fastutil::c10163::m37, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;Ljava/lang/Object;)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m36, descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;I)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2LongFunction", "getLong", "(Ljava/lang/Object;)J", Target::Mod { code: crate::m11_library_fastutil::c10163::m35, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;Ljava/lang/Object;)J", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/longs/Long2ObjectFunction", "get", "(J)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m34, descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;J)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2CharFunction", "getChar", "(Ljava/lang/Object;)C", Target::Mod { code: crate::m11_library_fastutil::c10163::m33, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;Ljava/lang/Object;)C", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/chars/Char2ObjectFunction", "get", "(C)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m32, descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;C)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2FloatFunction", "getFloat", "(Ljava/lang/Object;)F", Target::Mod { code: crate::m11_library_fastutil::c10163::m31, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;Ljava/lang/Object;)F", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/floats/Float2ObjectFunction", "get", "(F)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m30, descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;F)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2DoubleFunction", "getDouble", "(Ljava/lang/Object;)D", Target::Mod { code: crate::m11_library_fastutil::c10163::m29, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;Ljava/lang/Object;)D", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/doubles/Double2ObjectFunction", "get", "(D)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m28, descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;D)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m27, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m26, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Object2ReferenceFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m25, descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/objects/Reference2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_fastutil::c10163::m24, descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Reference2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ReferenceFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0d = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2DoubleFunction", "getDouble", "(Ljava/lang/Object;)D", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.d();
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2f: f32 = 0f32;
let mut s0a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s0f: f32 = 0f32;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2FloatFunction", "getFloat", "(Ljava/lang/Object;)F", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/Char2ObjectFunction", "get", "(C)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2CharFunction", "getChar", "(Ljava/lang/Object;)C", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2LongFunction", "getLong", "(Ljava/lang/Object;)J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.j();
return Ok(Value::J(s0j));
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
s0a = l0a.clone();
s1a = l1a.clone();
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntFunction", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ShortFunction", "getShort", "(Ljava/lang/Object;)S", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ByteFunction", "getByte", "(Ljava/lang/Object;)B", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectFunction",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/Function"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenByte", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;)Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2ByteFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeByte", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;)Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenShort", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;)Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2ShortFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeShort", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;)Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenInt", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeInt", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenLong", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;)Lit/unimi/dsi/fastutil/objects/Object2LongFunction;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2LongFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2LongFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeLong", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;)Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenChar", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;)Lit/unimi/dsi/fastutil/objects/Object2CharFunction;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2CharFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2CharFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeChar", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;)Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenFloat", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;)Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2FloatFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeFloat", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;)Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenDouble", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;)Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction<TV;>;)Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeDouble", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;)Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction<TK;>;)Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenObject", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TV;+TT;>;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<TK;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeObject", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TT;+TK;>;)Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<TT;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThenReference", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;)Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction<-TV;+TT;>;)Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction<TK;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "composeReference", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;)Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction<-TT;+TK;>;)Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction<TT;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeReference$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Reference2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenReference$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ReferenceFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeObject$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenObject$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/doubles/Double2ObjectFunction;D)Ljava/lang/Object;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenDouble$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2DoubleFunction;Ljava/lang/Object;)D", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/floats/Float2ObjectFunction;F)Ljava/lang/Object;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenFloat$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2FloatFunction;Ljava/lang/Object;)F", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeChar$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;C)Ljava/lang/Object;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenChar$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2CharFunction;Ljava/lang/Object;)C", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeLong$0", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;J)Ljava/lang/Object;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenLong$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2LongFunction;Ljava/lang/Object;)J", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeInt$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;I)Ljava/lang/Object;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenInt$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;Ljava/lang/Object;)I", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeShort$0", descriptor: "(Lit/unimi/dsi/fastutil/shorts/Short2ObjectFunction;S)Ljava/lang/Object;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenShort$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ShortFunction;Ljava/lang/Object;)S", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$composeByte$0", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;B)Ljava/lang/Object;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThenByte$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ByteFunction;Ljava/lang/Object;)B", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/Function<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
