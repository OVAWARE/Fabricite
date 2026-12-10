#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/CheckedFunction",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "apply", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TI;)TO;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Ljava/util/function/Function;)Lorg/spongepowered/configurate/util/CheckedFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;>(Ljava/util/function/Function<TI;TO;>;)Lorg/spongepowered/configurate/util/CheckedFunction<TI;TO;Ljava/lang/RuntimeException;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<I:Ljava/lang/Object;O:Ljava/lang/Object;E:Ljava/lang/Exception;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
