#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/ConfigValueType", "$VALUES", "[Lcom/typesafe/config/ConfigValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/ConfigValueType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/ConfigValueType;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("OBJECT"));
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "OBJECT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LIST"));
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "LIST", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NUMBER"));
s3i = 2i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "NUMBER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("BOOLEAN"));
s3i = 3i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "BOOLEAN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NULL"));
s3i = 4i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "NULL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/ConfigValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("STRING"));
s3i = 5i32;
rt.enter(crate::m0_com_typesafe_config::c41::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/ConfigValueType", "STRING", Value::R(s0a.clone()))?;
s0i = 6i32;
s0a = rt.new_ref_array("com/typesafe/config/ConfigValueType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "BOOLEAN", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/ConfigValueType", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/ConfigValueType",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/ConfigValueType;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/ConfigValueType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "OBJECT", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LIST", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "BOOLEAN", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NULL", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "STRING", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/ConfigValueType;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/ConfigValueType;>;"), annotations: &[] },
    record: &[],
};
