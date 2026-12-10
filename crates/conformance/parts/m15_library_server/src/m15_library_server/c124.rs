#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/parsing/packrat/ParseState",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "scope", descriptor: "()Lnet/minecraft/util/parsing/packrat/Scope;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "errorCollector", descriptor: "()Lnet/minecraft/util/parsing/packrat/ErrorCollector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lnet/minecraft/util/parsing/packrat/ErrorCollector<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseTopRule", descriptor: "(Lnet/minecraft/util/parsing/packrat/NamedRule;)Ljava/util/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lnet/minecraft/util/parsing/packrat/NamedRule<TS;TT;>;)Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lnet/minecraft/util/parsing/packrat/NamedRule;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lnet/minecraft/util/parsing/packrat/NamedRule<TS;TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "input", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TS;"), annotations: &[] }, default: None },
        MethodInfo { name: "mark", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "restore", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "acquireControl", descriptor: "()Lnet/minecraft/util/parsing/packrat/Control;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "releaseControl", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "silent", descriptor: "()Lnet/minecraft/util/parsing/packrat/ParseState;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lnet/minecraft/util/parsing/packrat/ParseState<TS;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<S:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
