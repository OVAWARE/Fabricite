#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/CaptureType",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/Type"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "getUpperBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setUpperBounds", descriptor: "([Ljava/lang/reflect/Type;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLowerBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTypeVariable", descriptor: "()Ljava/lang/reflect/TypeVariable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/lang/reflect/TypeVariable<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getWildcardType", descriptor: "()Ljava/lang/reflect/WildcardType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
