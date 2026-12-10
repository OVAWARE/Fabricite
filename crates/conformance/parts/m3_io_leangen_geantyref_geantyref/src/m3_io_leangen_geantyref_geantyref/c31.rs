#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/AnnotatedCaptureType",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/AnnotatedType"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "getAnnotatedUpperBounds", descriptor: "()[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedLowerBounds", descriptor: "()[Ljava/lang/reflect/AnnotatedType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedTypeVariable", descriptor: "()Ljava/lang/reflect/AnnotatedTypeVariable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAnnotatedWildcardType", descriptor: "()Ljava/lang/reflect/AnnotatedWildcardType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setAnnotatedUpperBounds", descriptor: "([Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x600, signature: None, annotations: &[] },
    record: &[],
};
