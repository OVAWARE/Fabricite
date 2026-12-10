#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/kinds/Functor",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/Kind1"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "unbox", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/Functor;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F::Lcom/mojang/datafixers/kinds/K1;Mu::Lcom/mojang/datafixers/kinds/Functor$Mu;>(Lcom/mojang/datafixers/kinds/App<TMu;TF;>;)Lcom/mojang/datafixers/kinds/Functor<TF;TMu;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TR;>;Lcom/mojang/datafixers/kinds/App<TF;TT;>;)Lcom/mojang/datafixers/kinds/App<TF;TR;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<F::Lcom/mojang/datafixers/kinds/K1;Mu::Lcom/mojang/datafixers/kinds/Functor$Mu;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/Kind1<TF;TMu;>;"), annotations: &[] },
    record: &[],
};
