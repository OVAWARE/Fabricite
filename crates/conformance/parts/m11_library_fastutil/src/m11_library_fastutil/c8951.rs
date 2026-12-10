#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/longs/LongPredicate",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/Predicate", "java/util/function/LongPredicate"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "test", descriptor: "(Ljava/lang/Long;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "and", descriptor: "(Ljava/util/function/LongPredicate;)Lit/unimi/dsi/fastutil/longs/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongPredicate;)Lit/unimi/dsi/fastutil/longs/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Predicate<-Ljava/lang/Long;>;)Ljava/util/function/Predicate<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Lit/unimi/dsi/fastutil/longs/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/util/function/LongPredicate;)Lit/unimi/dsi/fastutil/longs/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongPredicate;)Lit/unimi/dsi/fastutil/longs/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/util/function/Predicate;)Ljava/util/function/Predicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Predicate<-Ljava/lang/Long;>;)Ljava/util/function/Predicate<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Ljava/util/function/Predicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "test", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/util/function/LongPredicate;)Ljava/util/function/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "negate", descriptor: "()Ljava/util/function/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Ljava/util/function/LongPredicate;)Ljava/util/function/LongPredicate;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$or$0", descriptor: "(Ljava/util/function/LongPredicate;J)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$negate$0", descriptor: "(J)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$and$0", descriptor: "(Ljava/util/function/LongPredicate;J)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/function/Predicate<Ljava/lang/Long;>;Ljava/util/function/LongPredicate;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
