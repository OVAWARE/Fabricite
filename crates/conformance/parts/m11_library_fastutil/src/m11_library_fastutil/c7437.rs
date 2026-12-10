#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/IntObjectBiConsumer",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/BiConsumer"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(ITV;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Integer;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Integer;TV;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;)Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer<TV;>;)Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/BiConsumer;)Ljava/util/function/BiConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-Ljava/lang/Integer;-TV;>;)Ljava/util/function/BiConsumer<Ljava/lang/Integer;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$andThen$0", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntObjectBiConsumer;ILjava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/function/BiConsumer<Ljava/lang/Integer;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
