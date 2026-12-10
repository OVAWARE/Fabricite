#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/ListBuilder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "ops", descriptor: "()Lcom/mojang/serialization/DynamicOps;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withErrorsFrom", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/mojang/serialization/DataResult<*>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Encoder;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(TE;Lcom/mojang/serialization/Encoder<TE;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;Lcom/mojang/serialization/Encoder;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<TE;>;Lcom/mojang/serialization/Encoder<TE;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$addAll$0", descriptor: "(Lcom/mojang/serialization/Encoder;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
