#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c44::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/typesafe/config/impl/ConfigNodeField", "children", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 47; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigNode", "tokens", "()Ljava/util/Collection;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 16; continue 'run;
}
47 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 45; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/AbstractConfigNodeValue"));
if s0i == 0 { pc = 39; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNodeValue")?;
return Ok(Value::R(s0a.clone()));
}
39 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
45 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Field node doesn't have a value"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 45; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodePath"));
if s0i == 0 { pc = 39; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodePath")?;
return Ok(Value::R(s0a.clone()));
}
39 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
45 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Field node doesn't have a path"));
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 68; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeSingleToken"));
if s0i == 0 { pc = 65; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNodeSingleToken")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeSingleToken", "token", "()Lcom/typesafe/config/impl/Token;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "PLUS_EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 63; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "COLON", "Lcom/typesafe/config/impl/Token;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 63; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l3a.clone();
s1a = rt.get_static("com/typesafe/config/impl/Tokens", "EQUALS", "Lcom/typesafe/config/impl/Token;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 65; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
65 => {
pc = 8; continue 'run;
}
68 => {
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
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeField", "children", "Ljava/util/ArrayList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigNode")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNodeComment"));
if s0i == 0 { pc = 56; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNodeComment")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNodeComment", "commentText", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 56; continue 'run;
}
56 => {
pc = 16; continue 'run;
}
59 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNodeField",
    super_name: "com/typesafe/config/impl/AbstractConfigNode",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "tokens", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceValue", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigNodeValue;)Lcom/typesafe/config/impl/ConfigNodeField;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Lcom/typesafe/config/impl/AbstractConfigNodeValue;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "()Lcom/typesafe/config/impl/ConfigNodePath;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "separator", descriptor: "()Lcom/typesafe/config/impl/Token;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comments", descriptor: "()Ljava/util/List;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "children", descriptor: "Ljava/util/ArrayList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/ArrayList<Lcom/typesafe/config/impl/AbstractConfigNode;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
