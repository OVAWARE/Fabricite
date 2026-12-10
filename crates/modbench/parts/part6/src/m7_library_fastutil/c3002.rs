#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/chars/CharComparator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "compare", descriptor: "(CC)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Character;Ljava/lang/Character;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Character;>;)Ljava/util/Comparator<Ljava/lang/Character;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<+TU;>;)Lit/unimi/dsi/fastutil/chars/CharComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction<+TU;>;Ljava/util/Comparator<-TU;>;)Lit/unimi/dsi/fastutil/chars/CharComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparingInt", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingLong", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2LongFunction;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingDouble", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2DoubleFunction;)Lit/unimi/dsi/fastutil/chars/CharComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Ljava/util/Comparator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "$deserializeLambda$", descriptor: "(Ljava/lang/invoke/SerializedLambda;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingDouble$757ae4da$1", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2DoubleFunction;CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingLong$d01435c4$1", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2LongFunction;CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingInt$e7399ff6$1", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2IntFunction;CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$267813b6$1", descriptor: "(Ljava/util/Comparator;Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$98f60131$1", descriptor: "(Lit/unimi/dsi/fastutil/chars/Char2ObjectFunction;CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$thenComparing$2b1ecd07$1", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharComparator;CC)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/Comparator<Ljava/lang/Character;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
