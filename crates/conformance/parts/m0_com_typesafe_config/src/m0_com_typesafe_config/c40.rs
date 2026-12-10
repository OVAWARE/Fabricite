#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigImpl").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c73::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigValueFactory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromAnyRef", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromMap", descriptor: "(Ljava/util/Map;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/String;+Ljava/lang/Object;>;Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromIterable", descriptor: "(Ljava/lang/Iterable;Ljava/lang/String;)Lcom/typesafe/config/ConfigList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<+Ljava/lang/Object;>;Ljava/lang/String;)Lcom/typesafe/config/ConfigList;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromAnyRef", descriptor: "(Ljava/lang/Object;)Lcom/typesafe/config/ConfigValue;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromMap", descriptor: "(Ljava/util/Map;)Lcom/typesafe/config/ConfigObject;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/String;+Ljava/lang/Object;>;)Lcom/typesafe/config/ConfigObject;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromIterable", descriptor: "(Ljava/lang/Iterable;)Lcom/typesafe/config/ConfigList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<+Ljava/lang/Object;>;)Lcom/typesafe/config/ConfigList;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
