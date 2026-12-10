#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c50::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i >= s1i { pc = 47; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Created concatenation with less than 2 items: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
47 => {
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 57; continue 'run;
}
57 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 127; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l5a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
if s0i == 0 { pc = 114; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("ConfigConcatenation should never be nested: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
114 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Unmergeable"));
if s0i == 0 { pc = 124; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0i = 1i32;
l3i = s0i;
pc = 124; continue 'run;
}
124 => {
pc = 57; continue 'run;
}
127 => {
s0i = l3i;
if s0i != 0 { pc = 158; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Created concatenation without an unmergeable in it: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
158 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$NotResolved")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("need to Config#resolve(), see the API docs for Config#resolve(); substitution not resolved: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c9::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c55::m1, &[Value::R(s0a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = l0a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c55::m1, &[Value::R(s0a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigConcatenation")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s3a)?.r();
rt.enter(crate::m0_com_typesafe_config::c55::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "singleton", "(Ljava/lang/Object;)Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigString"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigString")?;
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigString", "wasQuoted", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l2a = s0a.take();
s0a = l1a.clone();
l3a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
pc = 63; continue 'run;
}
41 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 63; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 63; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.init("com/typesafe/config/impl/DefaultTransformer").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c101::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
pc = 63; continue 'run;
}
63 => {
s0a = None;
l4a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 90; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 90; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l3a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "withFallback", "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
pc = 299; continue 'run;
}
90 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 120; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i == 0 { pc = 120; continue 'run; }
pc = 104; continue 'run;
}
104 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
s1a = l3a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigList")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigList", "concatenate", "(Lcom/typesafe/config/impl/SimpleConfigList;)Lcom/typesafe/config/impl/SimpleConfigList;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
pc = 299; continue 'run;
}
120 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SimpleConfigList"));
if s0i != 0 { pc = 134; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/ConfigObject"));
if s0i == 0 { pc = 147; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = l3a.clone();
s0i = rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m7, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 147; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l2a.clone();
l4a = s0a.take();
pc = 299; continue 'run;
}
147 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
if s0i != 0 { pc = 161; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
if s0i == 0 { pc = 171; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("unflattened ConfigConcatenation"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
171 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Unmergeable"));
if s0i != 0 { pc = 299; continue 'run; }
pc = 178; continue 'run;
}
178 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/Unmergeable"));
if s0i == 0 { pc = 188; continue 'run; }
pc = 185; continue 'run;
}
185 => {
pc = 299; continue 'run;
}
188 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "transformToString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "transformToString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 210; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 255; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = Some(rt.intern("Cannot concatenate object or list with a non-object-or-list, "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern(" and "));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = Some(rt.intern(" are not compatible"));
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
255 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Quoted")?;
s1a = s0a.clone(); 
s2a = l7a.clone();
s3a = rt.new_object("java/lang/StringBuilder")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s4a.clone())])?;
s4a = l5a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s4a = l6a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c95::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l4a = s0a.take();
pc = 299; continue 'run;
}
299 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 313; continue 'run; }
pc = 304; continue 'run;
}
304 => {
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 331; continue 'run;
}
313 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "remove", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 331; continue 'run;
}
331 => {
return Ok(Value::Void);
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
if s0i >= s1i { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 33; continue 'run;
}
33 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 87; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
if s0i == 0 { pc = 76; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigConcatenation")?;
s1a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 84; continue 'run;
}
76 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 84; continue 'run;
}
84 => {
pc = 33; continue 'run;
}
87 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 108; continue 'run;
}
108 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 154; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l4a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 145; continue 'run; }
pc = 135; continue 'run;
}
135 => {
s0a = l2a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 151; continue 'run;
}
145 => {
s0a = l2a.clone();
s1a = l4a.clone();
rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 151; continue 'run;
}
151 => {
pc = 108; continue 'run;
}
154 => {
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
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m9, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 37; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m24, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigConcatenation")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c55::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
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
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 122; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 2i32;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("concatenation has "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2a = Some(rt.intern(" pieces:"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 65; continue 'run;
}
65 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 122; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l6a = s0a.take();
s0i = l3i;
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2i = l4i;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s2a = Some(rt.intern(": "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
l4i = l4i.wrapping_add(1i32);
pc = 65; continue 'run;
}
122 => {
s0a = l2a.clone();
l3a = s0a.take();
s0a = l1a.clone();
l4a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 156; continue 'run;
}
156 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 271; continue 'run; }
pc = 166; continue 'run;
}
166 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l7a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrictToChild", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "unrestricted", "()Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone())])?.r();
s1a = l7a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "resolve", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l9a = s0a.take();
s0a = l9a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
l10a = s0a.take();
s0a = l9a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s1a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0i = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m32, &[]))?.i();
if s0i == 0 { pc = 250; continue 'run; }
pc = 223; continue 'run;
}
223 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "depth", "()I", &[Value::R(s0a.clone())])?.i();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("resolved concat piece to "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l10a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m34, &[Value::I(s0i), Value::R(s1a.clone())]))?;
pc = 250; continue 'run;
}
250 => {
s0a = l10a.clone();
if s0a.is_some() { pc = 258; continue 'run; }
pc = 255; continue 'run;
}
255 => {
pc = 268; continue 'run;
}
258 => {
s0a = l5a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 268; continue 'run;
}
268 => {
pc = 156; continue 'run;
}
271 => {
s0a = l5a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigConcatenation").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c55::m9, &[Value::R(s0a.clone())]))?.r();
l6a = s0a.take();
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i <= s1i { pc = 318; continue 'run; }
pc = 289; continue 'run;
}
289 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "options", "()Lcom/typesafe/config/ConfigResolveOptions;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigResolveOptions", "getAllowUnresolved", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 318; continue 'run; }
pc = 299; continue 'run;
}
299 => {
s0a = l4a.clone();
s1a = rt.new_object("com/typesafe/config/impl/ConfigConcatenation")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s3a.clone())])?.r();
s4a = l6a.clone();
rt.enter(crate::m0_com_typesafe_config::c55::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
318 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 335; continue 'run; }
pc = 328; continue 'run;
}
328 => {
s0a = l4a.clone();
s1a = None;
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
335 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 363; continue 'run; }
pc = 346; continue 'run;
}
346 => {
s0a = l4a.clone();
s1a = l6a.clone();
s2i = 0i32;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0a = rt.init("com/typesafe/config/impl/ResolveResult").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c129::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
363 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Bug in the library; resolved list was joined to too many values: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l6a.clone();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "UNRESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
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
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigConcatenation")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c55::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("com/typesafe/config/impl/AbstractConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c50::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 18; continue 'run;
}
18 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "relativized", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 18; continue 'run;
}
54 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigConcatenation")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.enter(crate::m0_com_typesafe_config::c55::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigConcatenation"));
if s0i == 0 { pc = 40; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "canEqual", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigConcatenation")?;
s1a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 1i32;
pc = 39; continue 'run;
}
38 => {
s0i = 0i32;
pc = 39; continue 'run;
}
39 => {
return Ok(Value::I(s0i));
}
40 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigConcatenation", "pieces", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 11; continue 'run;
}
11 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s2i = l2i;
s3i = l3i;
s4a = l4a.clone();
rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "render", "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::R(s4a.clone())])?;
pc = 11; continue 'run;
}
46 => {
return Ok(Value::Void);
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "newCopy", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/ConfigConcatenation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "relativized", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ConfigConcatenation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigConcatenation", "replaceChild", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/ConfigConcatenation;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigConcatenation",
    super_name: "com/typesafe/config/impl/AbstractConfigValue",
    interfaces: &["com/typesafe/config/impl/Unmergeable", "com/typesafe/config/impl/Container"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/ConfigOrigin;Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "notResolved", descriptor: "()Lcom/typesafe/config/ConfigException$NotResolved;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueType", descriptor: "()Lcom/typesafe/config/ConfigValueType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/ConfigConcatenation;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ignoresFallbacks", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmergedValues", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/ConfigConcatenation;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isIgnoredWhitespace", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/ArrayList;Lcom/typesafe/config/impl/AbstractConfigValue;)V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/ArrayList<Lcom/typesafe/config/impl/AbstractConfigValue;>;Lcom/typesafe/config/impl/AbstractConfigValue;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "consolidate", descriptor: "(Ljava/util/List;)Ljava/util/List;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;)Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concatenate", descriptor: "(Ljava/util/List;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;)Lcom/typesafe/config/impl/AbstractConfigValue;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolveSubstitutions", descriptor: "(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult<+Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolveStatus", descriptor: "()Lcom/typesafe/config/impl/ResolveStatus;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChild", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/ConfigConcatenation;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasDescendant", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativized", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ConfigConcatenation;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canEqual", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "render", descriptor: "(Ljava/lang/StringBuilder;IZLcom/typesafe/config/ConfigRenderOptions;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "relativized", descriptor: "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceChild", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "pieces", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/typesafe/config/impl/AbstractConfigValue;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
