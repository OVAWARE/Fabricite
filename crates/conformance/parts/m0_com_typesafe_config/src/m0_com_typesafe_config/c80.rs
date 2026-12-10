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
rt.enter(crate::m0_com_typesafe_config::c45::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/typesafe/config/impl/ConfigNodeComplexValue", "children", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeComplexValue", "children", "Ljava/util/ArrayList;", &s0a)?.r();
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
s0a = rt.get_field("com/typesafe/config/impl/ConfigNodeComplexValue", "children", "Ljava/util/ArrayList;", &s0a)?.r();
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

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNodeComplexValue",
    super_name: "com/typesafe/config/impl/AbstractConfigNodeValue",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "children", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tokens", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/Token;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indentText", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigNode;)Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNode", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/ConfigNodeComplexValue;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "children", descriptor: "Ljava/util/ArrayList;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: Some("Ljava/util/ArrayList<Lcom/typesafe/config/impl/AbstractConfigNode;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: None, annotations: &[] },
    record: &[],
};
