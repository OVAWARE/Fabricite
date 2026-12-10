#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectMap$FastEntrySet",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectSet"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "fastIterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectIterator<Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fastForEach", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectSet<Lit/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry<TK;TV;>;>;"), annotations: &[] },
    record: &[],
};
