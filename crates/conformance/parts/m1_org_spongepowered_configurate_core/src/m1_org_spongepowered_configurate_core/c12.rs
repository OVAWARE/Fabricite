#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/CommentedConfigurationNodeIntermediary",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ScopedConfigurationNode"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "comment", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comment", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "commentIfAbsent", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;)TN;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<N::Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary<TN;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;"), annotations: &[] },
    record: &[],
};
