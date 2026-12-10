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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/typesafe/config/ConfigSyntax", "CONF", "Lcom/typesafe/config/ConfigSyntax;")?.r();
pc = 17; continue 'run;
}
13 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigParseOptions", "getSyntax", "()Lcom/typesafe/config/ConfigSyntax;", &[Value::R(s0a.clone())])?.r();
pc = 17; continue 'run;
}
17 => {
l3a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigDocumentParser$ParseContext")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l1a.clone();
s4a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c58::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigDocumentParser$ParseContext", "parse", "()Lcom/typesafe/config/impl/ConfigNodeRoot;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigDocumentParser",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/ConfigNodeRoot;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/ConfigNodeRoot;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseValue", descriptor: "(Ljava/util/Iterator;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigNodeValue;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Iterator<Lcom/typesafe/config/impl/Token;>;Lcom/typesafe/config/ConfigOrigin;Lcom/typesafe/config/ConfigParseOptions;)Lcom/typesafe/config/impl/AbstractConfigNodeValue;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
