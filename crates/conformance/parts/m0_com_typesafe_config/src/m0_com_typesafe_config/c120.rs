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
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/Path", "first", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/Path", "remainder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 19; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("empty path"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.put_field("com/typesafe/config/impl/Path", "first", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i <= s1i { pc = 72; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0i = 1i32;
l3i = s0i;
pc = 42; continue 'run;
}
42 => {
s0i = l3i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 61; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l2a.clone();
s1a = l1a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendKey", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 42; continue 'run;
}
61 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/Path", "remainder", &s0a, Value::R(s1a.clone()))?;
pc = 77; continue 'run;
}
72 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/typesafe/config/impl/Path", "remainder", &s0a, Value::R(s1a.clone()))?;
pc = 77; continue 'run;
}
77 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c120::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("empty path"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
23 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s1a)?.r();
rt.put_field("com/typesafe/config/impl/Path", "first", &s0a, Value::R(s1a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 64; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendPath", "(Lcom/typesafe/config/impl/Path;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 64; continue 'run;
}
64 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 89; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/Path")?;
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendPath", "(Lcom/typesafe/config/impl/Path;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 64; continue 'run;
}
89 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/Path", "remainder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
l2a = s0a.take();
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 42; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendKey", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
l2a = s0a.take();
pc = 19; continue 'run;
}
42 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
pc = 2; continue 'run;
}
2 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
l1a = s0a.take();
pc = 2; continue 'run;
}
17 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s0a)?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendPath", "(Lcom/typesafe/config/impl/Path;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1a = l0a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendPath", "(Lcom/typesafe/config/impl/Path;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
l1i = l1i.wrapping_add(1i32);
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
22 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
l2i = s0i;
s0a = l0a.clone();
l3a = s0a.take();
pc = 4; continue 'run;
}
4 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 23; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = l2i;
if s0i <= 0 { pc = 23; continue 'run; }
pc = 12; continue 'run;
}
12 => {
l2i = l2i.wrapping_add(-1i32);
s0a = l3a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
l3a = s0a.take();
pc = 4; continue 'run;
}
23 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 15; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("bad call to subPath"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "subPath", "(I)Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/PathBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c121::m0, &[Value::R(s1a.clone())])?;
l4a = s0a.take();
s0i = l2i;
s1i = l1i;
s0i = s0i.wrapping_sub(s1i);
l5i = s0i;
pc = 35; continue 'run;
}
35 => {
s0i = l5i;
if s0i <= 0 { pc = 88; continue 'run; }
pc = 40; continue 'run;
}
40 => {
l5i = l5i.wrapping_add(-1i32);
s0a = l4a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "appendKey", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 35; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("subPath lastIndex out of range "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
88 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/PathBuilder", "result", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Path"));
if s0i == 0 { pc = 46; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Path")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 1i32;
pc = 45; continue 'run;
}
44 => {
s0i = 0i32;
pc = 45; continue 'run;
}
45 => {
return Ok(Value::I(s0i));
}
46 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 41i32;
s1i = 41i32;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
if s1a.is_some() { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s1i = 0i32;
pc = 31; continue 'run;
}
24 => {
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 31; continue 'run;
}
31 => {
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
11 => {
s0i = 0i32;
l2i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 54; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLetterOrDigit", "(C)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = l3i;
s1i = 45i32;
if s0i == s1i { pc = 48; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = l3i;
s1i = 95i32;
if s0i != s1i { pc = 46; continue 'run; }
pc = 43; continue 'run;
}
43 => {
pc = 48; continue 'run;
}
46 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
48 => {
l2i = l2i.wrapping_add(1i32);
pc = 13; continue 'run;
}
54 => {
s0i = 0i32;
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s0a)?.r();
s0i = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m15, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s1a)?.r();
s1a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 44; continue 'run;
}
35 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/Path", "first", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 44; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
if s0a.is_none() { pc = 66; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s1a = Some(rt.intern("."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/Path", "remainder", "Lcom/typesafe/config/impl/Path;", &s0a)?.r();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 66; continue 'run;
}
66 => {
return Ok(Value::Void);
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("Path("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c120::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m0_com_typesafe_config::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/PathParser").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c123::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/Path",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/impl/Path;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/String;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x80, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/List;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/Path;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Iterator;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Path;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remainder", descriptor: "()Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prepend", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subPath", descriptor: "(I)Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subPath", descriptor: "(II)Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startsWith", descriptor: "(Lcom/typesafe/config/impl/Path;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasFunkyChars", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendToStringBuilder", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/Path;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "first", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "remainder", descriptor: "Lcom/typesafe/config/impl/Path;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
