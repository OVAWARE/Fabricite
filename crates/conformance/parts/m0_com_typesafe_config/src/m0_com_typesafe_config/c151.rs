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
rt.put_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "source", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrictToChild", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "originalRestrict", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "isRestrictedToChild", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 89; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrictToChild", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "first", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 87; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrictToChild", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/Path", "remainder", "()Lcom/typesafe/config/impl/Path;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 85; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "source", "Lcom/typesafe/config/impl/ResolveSource;", &s2a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "resolve", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "unrestricted", "()Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "originalRestrict", "Lcom/typesafe/config/impl/Path;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
85 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
87 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
89 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "unrestricted", "()Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "source", "Lcom/typesafe/config/impl/ResolveSource;", &s2a)?.r();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "resolve", "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/impl/ResolveSource;)Lcom/typesafe/config/impl/ResolveResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.get_field("com/typesafe/config/impl/ResolveResult", "context", "Lcom/typesafe/config/impl/ResolveContext;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "unrestricted", "()Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "originalRestrict", "Lcom/typesafe/config/impl/Path;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ResolveContext", "restrict", "(Lcom/typesafe/config/impl/Path;)Lcom/typesafe/config/impl/ResolveContext;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/typesafe/config/impl/SimpleConfigObject$ResolveModifier", "context", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ResolveResult", "value", "Lcom/typesafe/config/impl/AbstractConfigValue;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfigObject$ResolveModifier",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/impl/AbstractConfigValue$Modifier"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/impl/ResolveContext;Lcom/typesafe/config/impl/ResolveSource;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "modifyChildMayThrow", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigValue;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "originalRestrict", descriptor: "Lcom/typesafe/config/impl/Path;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "context", descriptor: "Lcom/typesafe/config/impl/ResolveContext;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "source", descriptor: "Lcom/typesafe/config/impl/ResolveSource;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
