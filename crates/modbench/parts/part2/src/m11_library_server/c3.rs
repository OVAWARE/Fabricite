#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/AxisCycle",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lnet/minecraft/core/AxisCycle;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/core/AxisCycle;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "(IIILnet/minecraft/core/Direction$Axis;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "(DDDLnet/minecraft/core/Direction$Axis;)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "(Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/Direction$Axis;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lnet/minecraft/core/AxisCycle;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "between", descriptor: "(Lnet/minecraft/core/Direction$Axis;Lnet/minecraft/core/Direction$Axis;)Lnet/minecraft/core/AxisCycle;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lnet/minecraft/core/AxisCycle;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NONE", descriptor: "Lnet/minecraft/core/AxisCycle;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "FORWARD", descriptor: "Lnet/minecraft/core/AxisCycle;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "BACKWARD", descriptor: "Lnet/minecraft/core/AxisCycle;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "AXIS_VALUES", descriptor: "[Lnet/minecraft/core/Direction$Axis;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "VALUES", descriptor: "[Lnet/minecraft/core/AxisCycle;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lnet/minecraft/core/AxisCycle;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4421, signature: Some("Ljava/lang/Enum<Lnet/minecraft/core/AxisCycle;>;"), annotations: &[] },
    record: &[],
};
