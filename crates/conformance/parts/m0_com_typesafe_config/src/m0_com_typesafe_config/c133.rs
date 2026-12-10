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
rt.put_field("com/typesafe/config/impl/ResolveSource", "root", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("com/typesafe/config/impl/ResolveSource", "root", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m37, &[]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("*** finding '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 37; continue 'run;
}
37 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrictToChild", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s3a = s2a.clone(); 
s4a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c133::m1, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "resolve", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 120; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l6a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$ResultWithPath")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3a = l6a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ResolveSource$ValueWithPath", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s3a)?.r();
s2a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s3a = l6a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ResolveSource$ValueWithPath", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s3a)?.r();
rt.enter(crate::m0_com_typesafe_config::c131::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
120 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("resolved object to non-object "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" to "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
s0a = match rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
7 => {
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/typesafe/config/ConfigException$NotResolved") { s0a = Some(thrown.0); pc = 7; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("*** looking up '"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("' in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "attemptPeekWithPartialResolve", "(Ljava/lang/String;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 70; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c130::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 75; continue 'run;
}
70 => {
s0a = l2a.clone();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "prepend", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 75; continue 'run;
}
75 => {
l6a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 94; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$ValueWithPath")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3a = l6a.clone();
rt.enter(crate::m0_com_typesafe_config::c132::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
94 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigObject"));
if s0i == 0 { pc = 115; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s1a = l4a.clone();
s2a = l6a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
115 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$ValueWithPath")?;
s1a = s0a.clone(); 
s2a = None;
s3a = l6a.clone();
rt.enter(crate::m0_com_typesafe_config::c132::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("searching for "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 32; continue 'run;
}
32 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 64; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" - looking up relative to file it occurred in"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SubstitutionExpression", "path", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
if s0a.is_some() { pc = 241; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SubstitutionExpression", "path", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
s1i = l3i;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "subPath", "(I)Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0i = l3i;
if s0i <= 0 { pc = 162; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 143; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" - looking up relative to parent file"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 143; continue 'run;
}
143 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l4a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s1a)?.r();
s1a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s1a)?.r();
s2a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l4a = s0a.take();
pc = 162; continue 'run;
}
162 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
if s0a.is_some() { pc = 241; continue 'run; }
pc = 173; continue 'run;
}
173 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "options", "()Lcom/typesafe/config/ConfigResolveOptions;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigResolveOptions", "getUseSystemEnvironment", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 241; continue 'run; }
pc = 190; continue 'run;
}
190 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 230; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" - looking up in system environment"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 230; continue 'run;
}
230 => {
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m21, &[]))?.r();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l4a = s0a.take();
pc = 241; continue 'run;
}
241 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 281; continue 'run; }
pc = 247; continue 'run;
}
247 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource$ResultWithPath", "result", "Lcom/typesafe/config/impl/ResolveResult;", &s0a)?.r();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("resolved to "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l4a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 281; continue 'run;
}
281 => {
s0a = l4a.clone();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("can't push null parent"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 72; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("pushing parent "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" ==root "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s2a)?.r();
if !Rt::strings_equal(&s1a, &s2a) { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s1i = 1i32;
pc = 54; continue 'run;
}
53 => {
s1i = 0i32;
pc = 54; continue 'run;
}
54 => {
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" onto "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_some() { pc = 160; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 107; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s2a)?.r();
s3a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s4a = s3a.clone(); 
s5a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c130::m1, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.enter(crate::m0_com_typesafe_config::c133::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
107 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 158; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "hasDescendant", "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 158; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("***** BUG ***** tried to push parent "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" without having a path to it in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 158; continue 'run;
}
158 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
160 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "head", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Container")?;
l2a = s0a.take();
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 225; continue 'run; }
pc = 177; continue 'run;
}
177 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 225; continue 'run; }
pc = 181; continue 'run;
}
181 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0i = rt.invoke(Call::Interface, "com/typesafe/config/impl/Container", "hasDescendant", "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 225; continue 'run; }
pc = 194; continue 'run;
}
194 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("***** BUG ***** trying to push non-child of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", non-child was "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 225; continue 'run;
}
225 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "prepend", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c133::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s2a)?.r();
rt.enter(crate::m0_com_typesafe_config::c133::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "head", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Container")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 58; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Can only replace() the top node we're resolving; had "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" on top and tried to replace "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" overall list was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
58 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "tail", "()Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = None;
pc = 79; continue 'run;
}
69 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "tail", "()Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "head", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Container")?;
pc = 79; continue 'run;
}
79 => {
l4a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 92; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Container"));
if s0i != 0 { pc = 125; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 99; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
99 => {
s0a = l4a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s2a = None;
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/Container", "replaceChild", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "tail", "()Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s2a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
125 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 142; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/Container")?;
rt.enter(crate::m0_com_typesafe_config::c130::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
142 => {
s0a = l4a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/Container", "replaceChild", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "tail", "()Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s2a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 184; continue 'run; }
pc = 174; continue 'run;
}
174 => {
s0a = l6a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/Container")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "prepend", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/ResolveSource$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
184 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource$Node")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/Container")?;
rt.enter(crate::m0_com_typesafe_config::c130::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("replaceCurrentParent old "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" replacement "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 70; continue 'run;
}
70 => {
s0a = l1a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 77; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
77 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_none() { pc = 208; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0a = rt.init("com/typesafe/config/impl/ResolveSource").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c133::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l3a = s0a.take();
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 177; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("replaced "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" with "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("path was: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" is now "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 177; continue 'run;
}
177 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 197; continue 'run; }
pc = 181; continue 'run;
}
181 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "last", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c133::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
197 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = rt.init("com/typesafe/config/impl/SimpleConfigObject").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c152::m37, &[]))?.r();
rt.enter(crate::m0_com_typesafe_config::c133::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
208 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 229; continue 'run; }
pc = 216; continue 'run;
}
216 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
s2a = rt.enter(crate::m0_com_typesafe_config::c133::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c133::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
229 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("attempt to replace root "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" with "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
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
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 70; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("replaceWithinCurrentParent old "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" replacement "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("@"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Static, "java/lang/System", "identityHashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" in "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m33, &[Value::R(s0a.clone())]))?;
pc = 70; continue 'run;
}
70 => {
s0a = l1a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 77; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
77 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
if s0a.is_none() { pc = 128; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource$Node", "head", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/Container")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/Container", "replaceChild", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l4a.clone();
s2i = i32::from(rt.instance_of(&s2a, "com/typesafe/config/impl/Container"));
if s2i == 0 { pc = 123; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s2a = l4a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/Container")?;
pc = 124; continue 'run;
}
123 => {
s2a = None;
pc = 124; continue 'run;
}
124 => {
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveSource", "replaceCurrentParent", "(Lcom/typesafe/config/impl/Container;Lcom/typesafe/config/impl/Container;)Lcom/typesafe/config/impl/ResolveSource;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
128 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 159; continue 'run; }
pc = 136; continue 'run;
}
136 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Container"));
if s0i == 0 { pc = 159; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = rt.new_object("com/typesafe/config/impl/ResolveSource")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
s3a = rt.check_cast(s3a.take(), "com/typesafe/config/impl/Container")?;
s2a = rt.enter(crate::m0_com_typesafe_config::c133::m2, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c133::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
159 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("replace in parent not possible "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" with "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" in "));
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

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s1a = Some(rt.intern("ResolveSource(root="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "root", "Lcom/typesafe/config/impl/AbstractConfigObject;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", pathFromRoot="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveSource", "pathFromRoot", "Lcom/typesafe/config/impl/ResolveSource$Node;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ResolveSource",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/ResolveSource$Node;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/ResolveSource$Node<Lcom/typesafe/config/impl/Container;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rootMustBeObj", descriptor: "(Lcom/typesafe/config/impl/Container;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findInObject", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveSource$ResultWithPath;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findInObject", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveSource$ValueWithPath;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findInObject", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/ResolveSource$Node;)Lcom/typesafe/config/impl/ResolveSource$ValueWithPath;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/AbstractConfigObject;Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/ResolveSource$Node<Lcom/typesafe/config/impl/Container;>;)Lcom/typesafe/config/impl/ResolveSource$ValueWithPath;"), annotations: &[] }, default: None },
        MethodInfo { name: "lookupSubst", descriptor: "(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/SubstitutionExpression;I)Lcom/typesafe/config/impl/ResolveSource$ResultWithPath;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pushParent", descriptor: "(Lcom/typesafe/config/impl/Container;)Lcom/typesafe/config/impl/ResolveSource;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "resetParents", descriptor: "()Lcom/typesafe/config/impl/ResolveSource;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Lcom/typesafe/config/impl/ResolveSource$Node;Lcom/typesafe/config/impl/Container;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/typesafe/config/impl/ResolveSource$Node<Lcom/typesafe/config/impl/Container;>;Lcom/typesafe/config/impl/Container;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/ResolveSource$Node<Lcom/typesafe/config/impl/Container;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceCurrentParent", descriptor: "(Lcom/typesafe/config/impl/Container;Lcom/typesafe/config/impl/Container;)Lcom/typesafe/config/impl/ResolveSource;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceWithinCurrentParent", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/ResolveSource;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "root", descriptor: "Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "pathFromRoot", descriptor: "Lcom/typesafe/config/impl/ResolveSource$Node;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/typesafe/config/impl/ResolveSource$Node<Lcom/typesafe/config/impl/Container;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
