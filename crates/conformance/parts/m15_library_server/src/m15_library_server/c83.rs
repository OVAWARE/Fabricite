#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/TagType$StaticSize",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/TagType"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "skip", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(Ljava/io/DataInput;ILnet/minecraft/nbt/NbtAccounter;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<T::Lnet/minecraft/nbt/Tag;>Ljava/lang/Object;Lnet/minecraft/nbt/TagType<TT;>;"), annotations: &[] },
    record: &[],
};
