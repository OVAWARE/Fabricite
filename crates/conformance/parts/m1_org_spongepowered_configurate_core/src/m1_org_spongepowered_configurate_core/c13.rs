#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ConfigValue",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "get", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putChild", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "putChildIfAbsent", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;TA;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "child", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/AbstractConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterateChildren", descriptor: "()Ljava/lang/Iterable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/lang/Iterable<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "(Lorg/spongepowered/configurate/AbstractConfigurationNode;)Lorg/spongepowered/configurate/ConfigValue;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TA;)Lorg/spongepowered/configurate/ConfigValue<TN;TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x600, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;A:Lorg/spongepowered/configurate/AbstractConfigurationNode<TN;TA;>;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
