#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/parsing/packrat/Rule",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "parse", descriptor: "(Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/util/parsing/packrat/ParseState<TS;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromTerm", descriptor: "(Lnet/minecraft/util/parsing/packrat/Term;Lnet/minecraft/util/parsing/packrat/Rule$RuleAction;)Lnet/minecraft/util/parsing/packrat/Rule;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lnet/minecraft/util/parsing/packrat/Term<TS;>;Lnet/minecraft/util/parsing/packrat/Rule$RuleAction<TS;TT;>;)Lnet/minecraft/util/parsing/packrat/Rule<TS;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromTerm", descriptor: "(Lnet/minecraft/util/parsing/packrat/Term;Lnet/minecraft/util/parsing/packrat/Rule$SimpleRuleAction;)Lnet/minecraft/util/parsing/packrat/Rule;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lnet/minecraft/util/parsing/packrat/Term<TS;>;Lnet/minecraft/util/parsing/packrat/Rule$SimpleRuleAction<TS;TT;>;)Lnet/minecraft/util/parsing/packrat/Rule<TS;TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
