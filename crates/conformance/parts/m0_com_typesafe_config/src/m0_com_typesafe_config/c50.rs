#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
rt.put_field("com/typesafe/config/impl/AbstractConfigValue", "origin", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/typesafe/config/impl/AbstractConfigValue", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l3i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 29; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l1a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 23; continue 'run;
}
23 => {
l3i = l3i.wrapping_add(1i32);
pc = 2; continue 'run;
}
29 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 75; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("tried to replace "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" which is not in "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
75 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 102; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l4a.clone();
s1i = l3i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "set", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
pc = 111; continue 'run;
}
102 => {
s0a = l4a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Interface, "java/util/List", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 111; continue 'run;
}
111 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 123; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
123 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
33 => {
pc = 7; continue 'run;
}
36 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 43; continue 'run;
}
43 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 87; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Container"));
if s0i == 0 { pc = 84; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Container")?;
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "com/typesafe/config/impl/Container", "hasDescendant", "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 84; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
84 => {
pc = 43; continue 'run;
}
87 => {
s0i = 0i32;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "ignoresFallbacks", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("value class doesn't implement forced fallback-ignoring "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "ignoresFallbacks", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("method should not have been called with ignoresFallbacks=true "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
40 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigDelayedMerge")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c56::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/impl/Unmergeable", "unmergedValues", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/typesafe/config/impl/AbstractConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c46::m20, &[Value::R(s1a.clone())]))?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "constructDelayedMerge", "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.init("com/typesafe/config/impl/AbstractConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c46::m20, &[Value::R(s1a.clone())]))?.r();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "constructDelayedMerge", "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Objects must reimplement mergedWithObject"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithNonObject", "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 19; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallbacksIgnored", "()Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c50::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithTheUnmergeable", "(Ljava/util/Collection;Lcom/typesafe/config/impl/Unmergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithObject", "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigObject;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "requireNotIgnoringFallbacks", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithNonObject", "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/AbstractConfigValue", "origin", "Lcom/typesafe/config/impl/SimpleConfigOrigin;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "newCopy", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "ignoresFallbacks", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/MergeableValue")?;
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/MergeableValue", "toFallbackValue", "()Lcom/typesafe/config/ConfigValue;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Unmergeable"));
if s0i == 0 { pc = 35; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/Unmergeable")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithTheUnmergeable", "(Lcom/typesafe/config/impl/Unmergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
35 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithObject", "(Lcom/typesafe/config/impl/AbstractConfigObject;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "mergedWithNonObject", "(Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigValue"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigValue"));
if s0i == 0 { pc = 56; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "canEqual", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 54; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 1i32;
pc = 55; continue 'run;
}
54 => {
s0i = 0i32;
pc = 55; continue 'run;
}
55 => {
return Ok(Value::I(s0i));
}
56 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
11 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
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
s2i = 0i32;
s3i = 1i32;
s4a = None;
s5a = rt.init("com/typesafe/config/ConfigRenderOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c33::m2, &[]))?.r();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Ljava/lang/StringBuilder;IZLjava/lang/String;Lcom/typesafe/config/ConfigRenderOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = l1i;
l3i = s0i;
pc = 9; continue 'run;
}
9 => {
s0i = l3i;
if s0i <= 0 { pc = 26; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s1a = Some(rt.intern("    "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3i = l3i.wrapping_add(-1i32);
pc = 9; continue 'run;
}
26 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 105; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getJson", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m3, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
pc = 30; continue 'run;
}
23 => {
s0a = l4a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImplUtil").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c74::m4, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getJson", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 73; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l1a.clone();
s1a = Some(rt.intern(" : "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 105; continue 'run;
}
63 => {
s0a = l1a.clone();
s1a = Some(rt.intern(":"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 105; continue 'run;
}
73 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 98; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigRenderOptions", "getFormatted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 105; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l1a.clone();
s1i = 32i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 105; continue 'run;
}
98 => {
s0a = l1a.clone();
s1a = Some(rt.intern("="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 105; continue 'run;
}
105 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = l3i;
s4a = l5a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/typesafe/config/ConfigRenderOptions").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c33::m1, &[]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Lcom/typesafe/config/ConfigRenderOptions;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 0i32;
s3i = 1i32;
s4a = None;
s5a = l1a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Ljava/lang/StringBuilder;IZLjava/lang/String;Lcom/typesafe/config/ConfigRenderOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigObject", "toConfig", "()Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("atKey("));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(")"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s1a.clone())]))?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "atKey", "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "last", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "atKey", "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 44; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "last", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfig", "atKey", "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "parent", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 16; continue 'run;
}
44 => {
s0a = l4a.clone();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("atPath("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s2a = rt.init("com/typesafe/config/impl/Path").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c120::m20, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "atPath", "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "atKey", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "atPath", "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "toFallbackValue", "()Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/AbstractConfigValue",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigValue", "com/typesafe/config/impl/MergeableValue"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resolveSubstitutions", descriptor: "(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult<+Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolveStatus", descriptor: "()Lcom/typesafe/config/impl/ResolveStatus;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChildInList", descriptor: "(Ljava/util/List;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Ljava/util/List;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasDescendantInList", descriptor: "(Ljava/util/List;Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigValue;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "relativized", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toFallbackValue", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ignoresFallbacks", descriptor: "()Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallbacksIgnored", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "requireNotIgnoringFallbacks", descriptor: "()V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "constructDelayedMerge", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithTheUnmergeable", descriptor: "(Ljava/util/Collection;Lcom/typesafe/config/impl/Unmergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/Unmergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "delayMerge", descriptor: "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x12, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithObject", descriptor: "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigObject;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigObject;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithNonObject", descriptor: "(Ljava/util/Collection;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithTheUnmergeable", descriptor: "(Lcom/typesafe/config/impl/Unmergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithObject", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergedWithNonObject", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canEqual", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indent", descriptor: "(Ljava/lang/StringBuilder;ILcom/typesafe/config/ConfigRenderOptions;)V", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0xc, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "(Ljava/lang/StringBuilder;IZLjava/lang/String;Lcom/typesafe/config/ConfigRenderOptions;)V", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "(Lcom/typesafe/config/ConfigRenderOptions;)Ljava/lang/String;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atPath", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig;", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atPath", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/Config;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "origin", descriptor: "()Lcom/typesafe/config/ConfigOrigin;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigMergeable;", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toFallbackValue", descriptor: "()Lcom/typesafe/config/ConfigValue;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "origin", descriptor: "Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: None, annotations: &[] },
    record: &[],
};
