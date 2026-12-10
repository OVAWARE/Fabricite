#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/SortedIterable",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Iterable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "comparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Comparator<-TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Iterator<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x600, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/lang/Iterable<TT;>;"), annotations: &[] },
    record: &[],
};
