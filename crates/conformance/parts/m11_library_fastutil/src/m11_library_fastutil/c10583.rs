#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectIntBiConsumer",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/BiConsumer"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TK;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;Ljava/lang/Integer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;Ljava/lang/Integer;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIntBiConsumer;)Lit/unimi/dsi/fastutil/objects/ObjectIntBiConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectIntBiConsumer<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIntBiConsumer<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/BiConsumer;)Ljava/util/function/BiConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-TK;-Ljava/lang/Integer;>;)Ljava/util/function/BiConsumer<TK;Ljava/lang/Integer;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$andThen$0", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIntBiConsumer;Ljava/lang/Object;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/function/BiConsumer<TK;Ljava/lang/Integer;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
