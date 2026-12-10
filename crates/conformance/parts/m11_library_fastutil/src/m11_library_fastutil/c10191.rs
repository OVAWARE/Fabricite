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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "object2ObjectEntrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.enter(crate::m11_library_fastutil::c10163::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = rt.enter(crate::m11_library_fastutil::c10163::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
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
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 38; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = 1i32;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 41; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
41 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = 1i32;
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
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 21; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 27; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 39; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "computeIfAbsent", "(Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 40; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 40; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 66; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
66 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s1a = l1a.clone();
s2i = l5i;
if s2i == 0 { pc = 55; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s2a = l3a.clone();
pc = 56; continue 'run;
}
55 => {
s2a = None;
pc = 56; continue 'run;
}
56 => {
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_some() { pc = 84; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = l5i;
if s0i == 0 { pc = 81; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 81; continue 'run;
}
81 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
84 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "defaultReturnValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
s1a = l5a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "remove", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s1a = l1a.clone();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l6a.clone();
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap", "entrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectMap",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/Object2ObjectFunction", "java/util/Map"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultReturnValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "object2ObjectEntrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOrDefault", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "putIfAbsent", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;TV;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeIfAbsent", descriptor: "(Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Ljava/lang/Object;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TK;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeObjectIfAbsentPartial", descriptor: "(Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction;)Ljava/lang/Object;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<-TK;+TV;>;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "computeIfPresent", descriptor: "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/util/function/BiFunction<-TK;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "compute", descriptor: "(Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/util/function/BiFunction<-TK;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "merge", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/util/function/BiFunction;)Ljava/lang/Object;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;Ljava/util/function/BiFunction<-TV;-TV;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofEntries", descriptor: "([Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry;)Lit/unimi/dsi/fastutil/objects/Object2ObjectMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;)Lit/unimi/dsi/fastutil/objects/Object2ObjectMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "entry", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;)Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/Object2ObjectFunction<TK;TV;>;Ljava/util/Map<TK;TV;>;"), annotations: &[] },
    record: &[],
};
