#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Keyable",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "keys", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forStrings", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/Keyable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/function/Supplier<Ljava/util/stream/Stream<Ljava/lang/String;>;>;)Lcom/mojang/serialization/Keyable;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
