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
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c80::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ConfigNodeRoot", "origin", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNodeRoot",
    super_name: "com/typesafe/config/impl/ConfigNodeComplexValue",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;Lcom/typesafe/config/ConfigOrigin;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;Lcom/typesafe/config/ConfigOrigin;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "newNode", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ConfigNodeRoot;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/ConfigNodeRoot;"), annotations: &[] }, default: None },
        MethodInfo { name: "value", descriptor: "()Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigNodeValue;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeRoot;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasValue", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNode", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "origin", descriptor: "Lcom/typesafe/config/ConfigOrigin;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
