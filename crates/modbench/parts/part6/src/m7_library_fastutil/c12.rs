#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/Hash",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULT_INITIAL_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_LOAD_FACTOR", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3f400000))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "FAST_LOAD_FACTOR", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3f000000))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "VERY_FAST_LOAD_FACTOR", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x3e800000))), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_GROWTH_FACTOR", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x19, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "FREE", descriptor: "B", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x19, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "OCCUPIED", descriptor: "B", is_static: true, constant: Some(Constant::Int(-1)), meta: Meta { access: 0x19, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "REMOVED", descriptor: "B", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x19, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }, FieldInfo { name: "PRIMES", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
