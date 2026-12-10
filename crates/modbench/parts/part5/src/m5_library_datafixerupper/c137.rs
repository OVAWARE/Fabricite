#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Compressable",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/Keyable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "compressor", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/KeyCompressor;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Lcom/mojang/serialization/KeyCompressor<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
