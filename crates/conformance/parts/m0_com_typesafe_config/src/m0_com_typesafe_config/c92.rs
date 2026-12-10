#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "document", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "flavor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "baseOrigin", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includeContext", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", &s0a, Value::I(s1i))?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Found a concatenation node in JSON"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeConcatenation", "children", "()Ljava/util/Collection;", &[Value::R(s2a.clone())])?.r();
s2i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeConcatenation", "children", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 47; continue 'run;
}
47 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 102; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigNodeValue"));
if s0i == 0 { pc = 99; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigNodeValue")?;
s2a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 99; continue 'run;
}
99 => {
pc = 47; continue 'run;
}
102 => {
s0a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m10, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "baseOrigin", "Lcom/typesafe/config/ConfigOrigin;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", "I", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withLineNumber", "(I)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$Parse")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.enter(crate::m0_com_typesafe_config::c92::m2, &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c11::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", "Ljava/util/LinkedList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Bug in parser; tried to get current path when at root"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = rt.new_object("com/typesafe/config/impl/Path")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", "Ljava/util/LinkedList;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "java/util/LinkedList", "descendingIterator", "()Ljava/util/Iterator;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c120::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s0a)?.i();
l4i = s0i;
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSimpleValue"));
if s0i == 0 { pc = 24; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSimpleValue")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSimpleValue", "value", "()Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 108; continue 'run;
}
24 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeObject"));
if s0i == 0 { pc = 43; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeObject")?;
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 108; continue 'run;
}
43 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeArray"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeArray")?;
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 108; continue 'run;
}
62 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeConcatenation"));
if s0i == 0 { pc = 81; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeConcatenation")?;
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 108; continue 'run;
}
81 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Expecting a value but got wrong node type: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
108 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 147; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 147; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l3a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = rt.new_object("java/util/ArrayList")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "prependComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 147; continue 'run;
}
147 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s0a)?.i();
s1i = l4i;
if s0i == s1i { pc = 166; continue 'run; }
pc = 156; continue 'run;
}
156 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Bug in config parser: unbalanced array count"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
166 => {
s0a = l3a.clone();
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
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 55; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l4a.clone();
if s0a.is_some() { pc = 39; continue 'run; }
pc = 36; continue 'run;
}
36 => {
pc = 55; continue 'run;
}
39 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 19; continue 'run;
}
55 => {
s0a = l2a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "(I)Ljava/util/ListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "previous", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l6a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = None;
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
s4a = l1a.clone();
s3a = rt.invoke(Call::Static, "java/util/Collections", "singletonMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l7a = s0a.take();
pc = 104; continue 'run;
}
104 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 150; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/ListIterator", "previous", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s1a = l7a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonMap", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = None;
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "withComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l7a = s0a.take();
pc = 104; continue 'run;
}
150 => {
s0a = l7a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "isRequired", "()Z", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includeContext", "Lcom/typesafe/config/ConfigIncludeContext;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includeContext", "Lcom/typesafe/config/ConfigIncludeContext;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "parseOptions", "()Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone())])?.r();
s2i = l3i;
if s2i != 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s2i = 1i32;
pc = 27; continue 'run;
}
26 => {
s2i = 0i32;
pc = 27; continue 'run;
}
27 => {
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "setAllowMissing", "(Z)Lcom/typesafe/config/ConfigParseOptions;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigIncludeContext", "setParseOptions", "(Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/ConfigIncludeContext;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = rt.get_static("com/typesafe/config/impl/ConfigParser$1", "$SwitchMap$com$typesafe$config$impl$ConfigIncludeKind", "[I")?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "kind", "()Lcom/typesafe/config/impl/ConfigIncludeKind;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigIncludeKind", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 80, 2i32 => 148, 3i32 => 178, 4i32 => 201, _ => 224 }; continue 'run;
}
80 => {
s0a = match rt.new_object("java/net/URL") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "name", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/net/URL", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l6a = s0a.take();
pc = 127; continue 'run;
}
96 => {
l7a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("include url() specifies an invalid URL: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "name", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l7a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
127 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includer", "Lcom/typesafe/config/impl/FullIncluder;", &s0a)?.r();
s1a = l4a.clone();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/FullIncluder", "includeURL", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/net/URL;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l5a = s0a.take();
pc = 234; continue 'run;
}
148 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includer", "Lcom/typesafe/config/impl/FullIncluder;", &s0a)?.r();
s1a = l4a.clone();
s2a = rt.new_object("java/io/File")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
s4a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "name", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/io/File", "<init>", "(Ljava/lang/String;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/FullIncluder", "includeFile", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/io/File;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l5a = s0a.take();
pc = 234; continue 'run;
}
178 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includer", "Lcom/typesafe/config/impl/FullIncluder;", &s0a)?.r();
s1a = l4a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "name", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/FullIncluder", "includeResources", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l5a = s0a.take();
pc = 234; continue 'run;
}
201 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "includer", "Lcom/typesafe/config/impl/FullIncluder;", &s0a)?.r();
s1a = l4a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeInclude", "name", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/impl/FullIncluder", "include", "(Lcom/typesafe/config/ConfigIncludeContext;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l5a = s0a.take();
pc = 234; continue 'run;
}
224 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should not be reached"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
234 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s0a)?.i();
if s0i <= 0 { pc = 259; continue 'run; }
pc = 241; continue 'run;
}
241 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 259; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Due to current limitations of the config parser, when an include statement is nested inside a list value, ${} substitutions inside the included file cannot be resolved correctly. Either move the include outside of the list value or remove the ${} statements from the included file."));
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
259 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", "Ljava/util/LinkedList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/LinkedList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 284; continue 'run; }
pc = 269; continue 'run;
}
269 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m5, &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l5a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "relativized", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 284; continue 'run;
}
284 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 296; continue 'run;
}
296 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 378; continue 'run; }
pc = 306; continue 'run;
}
306 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l7a = s0a.take();
s0a = l5a.clone();
s1a = l7a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "get", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l8a = s0a.take();
s0a = l1a.clone();
s1a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l9a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 364; continue 'run; }
pc = 345; continue 'run;
}
345 => {
s0a = l1a.clone();
s1a = l7a.clone();
s2a = l8a.clone();
s3a = l9a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 375; continue 'run;
}
364 => {
s0a = l1a.clone();
s1a = l7a.clone();
s2a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 375; continue 'run;
}
375 => {
pc = 296; continue 'run;
}
378 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/net/MalformedURLException") { s0a = Some(thrown.0); pc = 96; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m2, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeObject", "children", "()Ljava/util/Collection;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 41; continue 'run;
}
41 => {
s0i = l7i;
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 729; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComment"));
if s0i == 0 { pc = 93; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0i = 0i32;
l4i = s0i;
s0a = l6a.clone();
s1a = l8a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComment")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComment", "commentText", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 723; continue 'run;
}
93 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 143; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 143; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0i = l4i;
if s0i == 0 { pc = 137; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = l6a.clone();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 137; continue 'run;
}
137 => {
s0i = 1i32;
l4i = s0i;
pc = 723; continue 'run;
}
143 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 177; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeInclude"));
if s0i == 0 { pc = 177; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l8a.clone();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/ConfigNodeInclude")?;
rt.enter(crate::m0_com_typesafe_config::c92::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0i = 0i32;
l4i = s0i;
pc = 723; continue 'run;
}
177 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeField"));
if s0i == 0 { pc = 723; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0i = 0i32;
l4i = s0i;
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeField")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeField", "path", "()Lcom/typesafe/config/impl/ConfigNodePath;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodePath", "value", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0a = l6a.clone();
s1a = l8a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeField")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeField", "comments", "()Ljava/util/List;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", "Ljava/util/LinkedList;", &s0a)?.r();
s1a = l9a.clone();
rt.invoke(Call::Virtual, "java/util/LinkedList", "push", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeField")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeField", "separator", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "PLUS_EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 264; continue 'run; }
pc = 240; continue 'run;
}
240 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s0a)?.i();
if s0i <= 0 { pc = 254; continue 'run; }
pc = 247; continue 'run;
}
247 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Due to current limitations of the config parser, += does not work nested inside a list. += expands to a ${} substitution and the path in ${} cannot currently refer to list elements. You might be able to move the += outside of the list and then refer to it from inside the list with ${}."));
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
254 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", &s0a, Value::I(s1i))?;
pc = 264; continue 'run;
}
264 => {
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeField")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeField", "value", "()Lcom/typesafe/config/impl/AbstractConfigNodeValue;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
s0a = l0a.clone();
s1a = l10a.clone();
s2a = l6a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l11a = s0a.take();
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeField")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeField", "separator", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "PLUS_EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 390; continue 'run; }
pc = 298; continue 'run;
}
298 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", &s0a, Value::I(s1i))?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2i = 2i32;
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l12a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigReference")?;
s1a = s0a.clone(); 
s2a = l11a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("com/typesafe/config/impl/SubstitutionExpression")?;
s4a = s3a.clone(); 
s5a = l0a.clone();
s5a = rt.enter(crate::m0_com_typesafe_config::c92::m5, &[Value::R(s5a.clone())])?.r();
s6i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c160::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i)])?;
rt.enter(crate::m0_com_typesafe_config::c94::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l13a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l11a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l11a.clone();
s3a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l14a = s0a.take();
s0a = l12a.clone();
s1a = l13a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l12a.clone();
s1a = l14a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l12a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m10, &[Value::R(s0a.clone())]))?.r();
l11a = s0a.take();
pc = 390; continue 'run;
}
390 => {
s0i = l7i;
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i >= s1i { pc = 537; continue 'run; }
pc = 402; continue 'run;
}
402 => {
l7i = l7i.wrapping_add(1i32);
pc = 405; continue 'run;
}
405 => {
s0i = l7i;
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 537; continue 'run; }
pc = 415; continue 'run;
}
415 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComment"));
if s0i == 0 { pc = 466; continue 'run; }
pc = 428; continue 'run;
}
428 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeComment")?;
l12a = s0a.take();
s0a = l11a.clone();
s1a = l11a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = l12a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComment", "commentText", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "appendComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
pc = 537; continue 'run;
}
466 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 525; continue 'run; }
pc = 479; continue 'run;
}
479 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
l12a = s0a.take();
s0a = l12a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COMMA", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 522; continue 'run; }
pc = 502; continue 'run;
}
502 => {
s0a = l12a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m14, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 516; continue 'run; }
pc = 513; continue 'run;
}
513 => {
pc = 522; continue 'run;
}
516 => {
l7i = l7i.wrapping_add(-1i32);
pc = 537; continue 'run;
}
522 => {
pc = 531; continue 'run;
}
525 => {
l7i = l7i.wrapping_add(-1i32);
pc = 537; continue 'run;
}
531 => {
l7i = l7i.wrapping_add(1i32);
pc = 405; continue 'run;
}
537 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "pathStack", "Ljava/util/LinkedList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/LinkedList", "pop", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l13a = s0a.take();
s0a = l13a.clone();
if s0a.is_some() { pc = 656; continue 'run; }
pc = 564; continue 'run;
}
564 => {
s0a = l2a.clone();
s1a = l12a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l14a = s0a.take();
s0a = l14a.clone();
if s0a.is_none() { pc = 642; continue 'run; }
pc = 582; continue 'run;
}
582 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 633; continue 'run; }
pc = 592; continue 'run;
}
592 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("JSON does not allow duplicate fields: '"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l12a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("' was already seen at "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l14a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "description", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
633 => {
s0a = l11a.clone();
s1a = l14a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
pc = 642; continue 'run;
}
642 => {
s0a = l2a.clone();
s1a = l12a.clone();
s2a = l11a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 723; continue 'run;
}
656 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "flavor", "Lcom/typesafe/config/ConfigSyntax;", &s0a)?.r();
s1a = rt.get_static("com/typesafe/config/ConfigSyntax", "JSON", "Lcom/typesafe/config/ConfigSyntax;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 676; continue 'run; }
pc = 666; continue 'run;
}
666 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("somehow got multi-element path in JSON mode"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
676 => {
s0a = l13a.clone();
s1a = l11a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigParser$ParseContext").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c92::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l14a = s0a.take();
s0a = l2a.clone();
s1a = l12a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l15a = s0a.take();
s0a = l15a.clone();
if s0a.is_none() { pc = 712; continue 'run; }
pc = 703; continue 'run;
}
703 => {
s0a = l14a.clone();
s1a = l15a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigObject;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l14a = s0a.take();
pc = 712; continue 'run;
}
712 => {
s0a = l2a.clone();
s1a = l12a.clone();
s2a = l14a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 723; continue 'run;
}
723 => {
l7i = l7i.wrapping_add(1i32);
pc = 41; continue 'run;
}
729 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m2, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = None;
l6a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeArray", "children", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
pc = 49; continue 'run;
}
49 => {
s0a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 271; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l7a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l8a = s0a.take();
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComment"));
if s0i == 0 { pc = 101; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l5a.clone();
s1a = l8a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComment")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComment", "commentText", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = 0i32;
l4i = s0i;
pc = 268; continue 'run;
}
101 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 203; continue 'run; }
pc = 109; continue 'run;
}
109 => {
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 203; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0i = l4i;
if s0i == 0 { pc = 153; continue 'run; }
pc = 138; continue 'run;
}
138 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 153; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = l5a.clone();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 197; continue 'run;
}
153 => {
s0a = l6a.clone();
if s0a.is_none() { pc = 197; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/util/ArrayList")?;
s4a = s3a.clone(); 
s5a = l5a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "appendComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
s0a = None;
l6a = s0a.take();
pc = 197; continue 'run;
}
197 => {
s0i = 1i32;
l4i = s0i;
pc = 268; continue 'run;
}
203 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigNodeValue"));
if s0i == 0 { pc = 268; continue 'run; }
pc = 211; continue 'run;
}
211 => {
s0i = 0i32;
l4i = s0i;
s0a = l6a.clone();
if s0a.is_none() { pc = 255; continue 'run; }
pc = 219; continue 'run;
}
219 => {
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/util/ArrayList")?;
s4a = s3a.clone(); 
s5a = l5a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "appendComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l5a.clone();
rt.invoke(Call::Interface, "java/util/List", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 255; continue 'run;
}
255 => {
s0a = l0a.clone();
s1a = l8a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigNodeValue")?;
s2a = l5a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
pc = 268; continue 'run;
}
268 => {
pc = 49; continue 'run;
}
271 => {
s0a = l6a.clone();
if s0a.is_none() { pc = 305; continue 'run; }
pc = 276; continue 'run;
}
276 => {
s0a = l3a.clone();
s1a = l6a.clone();
s2a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/util/ArrayList")?;
s4a = s3a.clone(); 
s5a = l5a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "appendComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 305; continue 'run;
}
305 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "arrayCount", &s0a, Value::I(s1i))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l1a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "document", "Lcom/typesafe/config/impl/ConfigNodeRoot;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeRoot", "children", "()Ljava/util/Collection;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 185; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComment"));
if s0i == 0 { pc = 74; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l2a.clone();
s1a = l5a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComment")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComment", "commentText", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = 0i32;
l3i = s0i;
pc = 182; continue 'run;
}
74 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 161; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.init("com/typesafe/config/impl/Tokens").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c176::m4, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 158; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/typesafe/config/impl/ConfigParser$ParseContext", "lineNumber", &s0a, Value::I(s1i))?;
s0i = l3i;
if s0i == 0 { pc = 125; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 125; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "java/util/ArrayList", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 156; continue 'run;
}
125 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 156; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = l1a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s2a = rt.new_object("java/util/ArrayList")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "appendComments", "(Ljava/util/List;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withOrigin", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Virtual, "java/util/ArrayList", "clear", "()V", &[Value::R(s0a.clone())])?;
pc = 185; continue 'run;
}
156 => {
s0i = 1i32;
l3i = s0i;
pc = 158; continue 'run;
}
158 => {
pc = 182; continue 'run;
}
161 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComplexValue"));
if s0i == 0 { pc = 182; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = l0a.clone();
s1a = l5a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComplexValue")?;
s2a = l2a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c92::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l1a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 182; continue 'run;
}
182 => {
pc = 26; continue 'run;
}
185 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigParser$ParseContext",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigSyntax;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/impl/ConfigNodeRoot;Lcom/typesafe/config/impl/FullIncluder;Lcom/typesafe/config/ConfigIncludeContext;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseConcatenation", descriptor: "(Lcom/typesafe/config/impl/ConfigNodeConcatenation;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lineOrigin", descriptor: "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseError", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigException;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseError", descriptor: "(Ljava/lang/String;Ljava/lang/Throwable;)Lcom/typesafe/config/ConfigException;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fullCurrentPath", descriptor: "()Lcom/typesafe/config/impl/Path;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigNodeValue;Ljava/util/List;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/typesafe/config/impl/AbstractConfigNodeValue;Ljava/util/List<Ljava/lang/String;>;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValueUnderPath", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseInclude", descriptor: "(Ljava/util/Map;Lcom/typesafe/config/impl/ConfigNodeInclude;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/Map<Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/ConfigNodeInclude;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parseObject", descriptor: "(Lcom/typesafe/config/impl/ConfigNodeObject;)Lcom/typesafe/config/impl/AbstractConfigObject;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseArray", descriptor: "(Lcom/typesafe/config/impl/ConfigNodeArray;)Lcom/typesafe/config/impl/SimpleConfigList;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "lineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "document", descriptor: "Lcom/typesafe/config/impl/ConfigNodeRoot;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "includer", descriptor: "Lcom/typesafe/config/impl/FullIncluder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "includeContext", descriptor: "Lcom/typesafe/config/ConfigIncludeContext;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "flavor", descriptor: "Lcom/typesafe/config/ConfigSyntax;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "baseOrigin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "pathStack", descriptor: "Ljava/util/LinkedList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/LinkedList<Lcom/typesafe/config/impl/Path;>;"), annotations: &[] } }, FieldInfo { name: "arrayCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
