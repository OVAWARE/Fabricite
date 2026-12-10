#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "deserializedFields", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "serializedFields", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData")?;
s1a = s0a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s3a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.enter(crate::m1_library_gson::c146::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;Ljava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Map<Ljava/lang/String;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;>;Ljava/util/List<Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "deserializedFields", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Map<Ljava/lang/String;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;>;"), annotations: &[] } }, FieldInfo { name: "serializedFields", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
