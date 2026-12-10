#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigParser$ParseContext")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = l0a.clone();
s5a = l2a.clone();
s5a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getIncluder", "()Lcom/typesafe/config/ConfigIncluder;", &[Value::R(s5a.clone())])?.r();
s5a = rt.init("com/typesafe/config/impl/SimpleIncluder").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c159::m12, &[Value::R(s5a.clone())]))?.r();
s6a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c92::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigParser$ParseContext", "parse", "()Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigParser",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lcom/typesafe/config/impl/ConfigNodeRoot;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;Lcom/typesafe/config/ConfigIncludeContext;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
