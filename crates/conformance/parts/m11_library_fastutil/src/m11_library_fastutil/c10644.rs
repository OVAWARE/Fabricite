#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectSet",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectCollection", "java/util/Set"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;)Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "([Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;>([TK;)Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectCollection<TK;>;Ljava/util/Set<TK;>;"), annotations: &[] },
    record: &[],
};
