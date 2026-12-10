#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "int2ObjectEntrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "int2ObjectEntrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m11_library_fastutil::c7007::m33, descriptor: "(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry;)V", is_static: true }, vec![Value::R(s0a.clone())]);
l3a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/Int2ObjectMap$FastEntrySet"));
if s0i == 0 { pc = 34; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/ints/Int2ObjectMap$FastEntrySet")?;
s1a = l3a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap$FastEntrySet", "fastForEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 41; continue 'run;
}
34 => {
s0a = l2a.clone();
s1a = l3a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSet", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 41; continue 'run;
}
41 => {
return Ok(Value::Void);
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
rt.invoke(Call::Special, "java/util/Map", "forEach", "(Ljava/util/function/BiConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 38; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l4a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
41 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
pc = 27; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
35 => {
s0a = l2a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1i = l1i;
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = l2a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l2a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1i = l1i;
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "computeIfAbsent", "(ILit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 40; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 40; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l2a.clone();
s1i = l1i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
69 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = 1i32;
pc = 42; continue 'run;
}
41 => {
s0i = 0i32;
pc = 42; continue 'run;
}
42 => {
l5i = s0i;
s0a = l2a.clone();
s1i = l1i;
s1a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)])?.r();
s2i = l5i;
if s2i == 0 { pc = 58; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s2a = l3a.clone();
pc = 59; continue 'run;
}
58 => {
s2a = None;
pc = 59; continue 'run;
}
59 => {
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_some() { pc = 87; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0i = l5i;
if s0i == 0 { pc = 84; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 84; continue 'run;
}
84 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
87 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "containsKey", "(I)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l3a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
71 => {
s0a = l7a.clone();
l6a = s0a.take();
pc = 81; continue 'run;
}
78 => {
s0a = l2a.clone();
l6a = s0a.take();
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "entrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry", "getIntKey", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntObjectBiConsumer", "accept", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/Int2ObjectMap",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/ints/Int2ObjectFunction", "java/util/Map"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "int2ObjectEntrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<Ljava/util/Map$Entry<Ljava/lang/Integer;TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Integer;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Integer;TV;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(I)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;)V", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer<-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/BiConsumer;)V", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-Ljava/lang/Integer;-TV;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TV;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "putIfAbsent", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(ILjava/lang/Object;)Z", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(ILjava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;TV;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(ILjava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeIfAbsent", descriptor: "(ILjava/util/function/IntFunction;)Ljava/lang/Object;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/function/IntFunction<+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeIfAbsent", descriptor: "(ILit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeIfAbsentPartial", descriptor: "(ILit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Ljava/lang/Object;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TV;>;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "computeIfPresent", descriptor: "(ILjava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/function/BiFunction<-Ljava/lang/Integer;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "compute", descriptor: "(ILjava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILjava/util/function/BiFunction<-Ljava/lang/Integer;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "merge", descriptor: "(ILjava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ITV;Ljava/util/function/BiFunction<-TV;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofEntries", descriptor: "([Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry;)Lit/unimi/dsi/fastutil/ints/Int2ObjectMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<V:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectMap<TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "entry", descriptor: "(ILjava/lang/Object;)Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(ITV;)Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$forEach$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;Lit/unimi/dsi/fastutil/ints/Int2ObjectMap$Entry;)V", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;Ljava/util/Map<Ljava/lang/Integer;TV;>;"), annotations: &[] },
    record: &[],
};
