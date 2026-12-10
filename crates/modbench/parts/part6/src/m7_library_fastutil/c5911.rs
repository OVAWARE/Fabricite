#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatConsumer",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/Consumer", "java/util/function/DoubleConsumer"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(D)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Float;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)Lit/unimi/dsi/fastutil/floats/FloatConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/DoubleConsumer;)Lit/unimi/dsi/fastutil/floats/FloatConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Float;>;)Ljava/util/function/Consumer<Ljava/lang/Float;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/DoubleConsumer;)Ljava/util/function/DoubleConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThen$0", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;F)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/function/Consumer<Ljava/lang/Float;>;Ljava/util/function/DoubleConsumer;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
