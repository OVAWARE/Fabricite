#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/longs/LongConsumer",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/Consumer", "java/util/function/LongConsumer"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Long;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/LongConsumer;)Lit/unimi/dsi/fastutil/longs/LongConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongConsumer;)Lit/unimi/dsi/fastutil/longs/LongConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Long;>;)Ljava/util/function/Consumer<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/LongConsumer;)Ljava/util/function/LongConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThen$0", descriptor: "(Ljava/util/function/LongConsumer;J)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/function/Consumer<Ljava/lang/Long;>;Ljava/util/function/LongConsumer;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
