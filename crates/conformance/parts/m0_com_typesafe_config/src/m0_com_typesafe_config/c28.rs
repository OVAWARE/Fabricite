#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "unwrapped", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigObject",
    super_name: "java/lang/Object",
    interfaces: &["com/typesafe/config/ConfigValue", "java/util/Map"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "toConfig", descriptor: "()Lcom/typesafe/config/Config;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOnlyKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withoutKey", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withValue", descriptor: "(Ljava/lang/String;Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigObject;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withOrigin", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withFallback", descriptor: "(Lcom/typesafe/config/ConfigMergeable;)Lcom/typesafe/config/ConfigMergeable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Lcom/typesafe/config/ConfigValue;Ljava/util/Map<Ljava/lang/String;Lcom/typesafe/config/ConfigValue;>;"), annotations: &[] },
    record: &[],
};
