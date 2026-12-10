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
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "serializedName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "field", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "fieldName", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/Field;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readIntoArray", descriptor: "(Lcom/google/gson/stream/JsonReader;I[Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readIntoField", descriptor: "(Lcom/google/gson/stream/JsonReader;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serializedName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "field", descriptor: "Ljava/lang/reflect/Field;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "fieldName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: None, annotations: &[] },
    record: &[],
};
