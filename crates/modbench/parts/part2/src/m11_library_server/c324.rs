#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/StreamTagVisitor",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "visitEnd", descriptor: "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Ljava/lang/String;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(B)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(S)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(I)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(J)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(F)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(D)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "([B)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "([I)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "([J)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitList", descriptor: "(Lnet/minecraft/nbt/TagType;I)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/nbt/TagType<*>;I)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "visitEntry", descriptor: "(Lnet/minecraft/nbt/TagType;)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/nbt/TagType<*>;)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "visitEntry", descriptor: "(Lnet/minecraft/nbt/TagType;Ljava/lang/String;)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/nbt/TagType<*>;Ljava/lang/String;)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "visitElement", descriptor: "(Lnet/minecraft/nbt/TagType;I)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/nbt/TagType<*>;I)Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "visitContainerEnd", descriptor: "()Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visitRootEntry", descriptor: "(Lnet/minecraft/nbt/TagType;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lnet/minecraft/nbt/TagType<*>;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
