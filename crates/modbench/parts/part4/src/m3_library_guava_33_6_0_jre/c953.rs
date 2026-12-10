#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/SetMultimap",
    super_name: "java/lang/Object",
    interfaces: &["com/google/common/collect/Multimap"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TK;)Ljava/util/Set<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)Ljava/util/Set<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TK;Ljava/lang/Iterable<+TV;>;)Ljava/util/Set<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "entries", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Set<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMap", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Map<TK;Ljava/util/Collection<TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "entries", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Object;)Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceValues", descriptor: "(Ljava/lang/Object;Ljava/lang/Iterable;)Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Lcom/google/common/collect/Multimap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
