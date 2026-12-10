#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/ObjectMapperFactoryImpl", "INSTANCE", "Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapper",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "factory", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyFactoryBuilder", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "factoryBuilder", descriptor: "()Lorg/spongepowered/configurate/objectmapping/ObjectMapper$Factory$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "save", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TV;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "fields", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/List<+Lorg/spongepowered/configurate/objectmapping/FieldData<*TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mappedType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canCreateInstances", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
