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
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c80::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNodeObject",
    super_name: "com/typesafe/config/impl/ConfigNodeComplexValue",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Collection;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "newNode", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;)Lcom/typesafe/config/impl/ConfigNodeObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasValue", descriptor: "(Lcom/typesafe/config/impl/Path;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "changeValueOnPath", descriptor: "(Lcom/typesafe/config/impl/Path;Lcom/typesafe/config/impl/AbstractConfigNodeValue;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValueOnPath", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigNodeValue;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValueOnPath", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/impl/AbstractConfigNodeValue;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValueOnPath", descriptor: "(Lcom/typesafe/config/impl/ConfigNodePath;Lcom/typesafe/config/impl/AbstractConfigNodeValue;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indentation", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: Some("()Ljava/util/Collection<Lcom/typesafe/config/impl/AbstractConfigNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addValueOnPath", descriptor: "(Lcom/typesafe/config/impl/ConfigNodePath;Lcom/typesafe/config/impl/AbstractConfigNodeValue;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeValueOnPath", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigSyntax;)Lcom/typesafe/config/impl/ConfigNodeObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNode", descriptor: "(Ljava/util/Collection;)Lcom/typesafe/config/impl/ConfigNodeComplexValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
