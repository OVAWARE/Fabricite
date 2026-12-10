#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/IntUnaryOperator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/UnaryOperator", "java/util/function/IntUnaryOperator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "apply", descriptor: "(I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identity", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntUnaryOperator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negation", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntUnaryOperator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "applyAsInt", descriptor: "(I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "apply", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "apply", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$negation$0", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$identity$0", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/function/UnaryOperator<Ljava/lang/Integer;>;Ljava/util/function/IntUnaryOperator;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
