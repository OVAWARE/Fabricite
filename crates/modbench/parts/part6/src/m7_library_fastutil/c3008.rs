#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/chars/CharConsumer",
    super_name: "java/lang/Object",
    interfaces: &["java/util/function/Consumer", "java/util/function/IntConsumer"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "accept", descriptor: "(C)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Character;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharConsumer;)Lit/unimi/dsi/fastutil/chars/CharConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/IntConsumer;)Lit/unimi/dsi/fastutil/chars/CharConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/function/Consumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Character;>;)Ljava/util/function/Consumer<Ljava/lang/Character;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "andThen", descriptor: "(Ljava/util/function/IntConsumer;)Ljava/util/function/IntConsumer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$andThen$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharConsumer;C)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/function/Consumer<Ljava/lang/Character;>;Ljava/util/function/IntConsumer;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
