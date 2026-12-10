#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/BidirectionalIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Iterator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "previous", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasPrevious", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Iterator<TK;>;"), annotations: &[] },
    record: &[],
};
