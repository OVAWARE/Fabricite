#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/CommentHandler",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "extractHeader", descriptor: "(Ljava/io/BufferedReader;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toComment", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/util/stream/Stream<Ljava/lang/String;>;)Ljava/util/stream/Stream<Ljava/lang/String;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/errorprone/annotations/Immutable;"],
    meta: Meta { access: 0x601, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/Immutable;", values: &[] }] },
    record: &[],
};
