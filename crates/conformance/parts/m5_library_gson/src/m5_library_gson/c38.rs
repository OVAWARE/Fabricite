#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/ReflectionAccessFilter",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "check", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/ReflectionAccessFilter$FilterResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Class<*>;)Lcom/google/gson/ReflectionAccessFilter$FilterResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BLOCK_INACCESSIBLE_JAVA", descriptor: "Lcom/google/gson/ReflectionAccessFilter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BLOCK_ALL_JAVA", descriptor: "Lcom/google/gson/ReflectionAccessFilter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BLOCK_ALL_ANDROID", descriptor: "Lcom/google/gson/ReflectionAccessFilter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BLOCK_ALL_PLATFORM", descriptor: "Lcom/google/gson/ReflectionAccessFilter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
