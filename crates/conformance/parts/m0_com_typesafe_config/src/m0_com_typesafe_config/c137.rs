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
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "$VALUES", "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?;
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
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedField").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c137::m0, &[]))?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 14; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedField").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c137::m0, &[]))?.r();
s1i = l0i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "UNKNOWN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UNKNOWN"));
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "UNKNOWN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("END_MARKER"));
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ROOT_VALUE"));
s3i = 2i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_VALUE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ROOT_WAS_CONFIG"));
s3i = 3i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_WAS_CONFIG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("VALUE_DATA"));
s3i = 4i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_DATA", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("VALUE_ORIGIN"));
s3i = 5i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_ORIGIN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_DESCRIPTION"));
s3i = 6i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_DESCRIPTION", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_LINE_NUMBER"));
s3i = 7i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_END_LINE_NUMBER"));
s3i = 8i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_TYPE"));
s3i = 9i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_URL"));
s3i = 10i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_URL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_COMMENTS"));
s3i = 11i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_COMMENTS", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_NULL_URL"));
s3i = 12i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_NULL_COMMENTS"));
s3i = 13i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_RESOURCE"));
s3i = 14i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_RESOURCE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ORIGIN_NULL_RESOURCE"));
s3i = 15i32;
rt.enter(crate::m0_com_typesafe_config::c137::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", Value::R(s0a.clone()))?;
s0i = 16i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/SerializedConfigValue$SerializedField", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "UNKNOWN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_VALUE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_WAS_CONFIG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_DATA", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_ORIGIN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_DESCRIPTION", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_TYPE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SerializedConfigValue$SerializedField",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "forInt", descriptor: "(I)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNKNOWN", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "END_MARKER", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ROOT_VALUE", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ROOT_WAS_CONFIG", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "VALUE_DATA", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "VALUE_ORIGIN", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_DESCRIPTION", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_LINE_NUMBER", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_END_LINE_NUMBER", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_TYPE", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_URL", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_COMMENTS", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_NULL_URL", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_NULL_COMMENTS", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_RESOURCE", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ORIGIN_NULL_RESOURCE", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;>;"), annotations: &[] },
    record: &[],
};
