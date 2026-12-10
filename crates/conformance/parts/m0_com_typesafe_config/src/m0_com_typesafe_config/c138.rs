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
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "$VALUES", "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "configType", &s0a, Value::R(s1a.clone()))?;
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
s1a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m0, &[]))?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 14; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m0, &[]))?.r();
s1i = l0i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 47; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigInt"));
if s0i == 0 { pc = 25; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "INT", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigLong"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LONG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigDouble"));
if s0i == 0 { pc = 87; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "DOUBLE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
return Ok(Value::R(s0a.clone()));
}
47 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m0, &[]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 57; continue 'run;
}
57 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 87; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "configType", "Lcom/typesafe/config/ConfigValueType;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 81; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
81 => {
l4i = l4i.wrapping_add(1i32);
pc = 57; continue 'run;
}
87 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("don't know how to serialize "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NULL"));
s3i = 0i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "NULL", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "NULL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("BOOLEAN"));
s3i = 1i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "BOOLEAN", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "BOOLEAN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("INT"));
s3i = 2i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "INT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LONG"));
s3i = 3i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LONG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("DOUBLE"));
s3i = 4i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "NUMBER", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("STRING"));
s3i = 5i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LIST"));
s3i = 6i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LIST", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("OBJECT"));
s3i = 7i32;
s4a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
rt.enter(crate::m0_com_typesafe_config::c138::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "OBJECT", Value::R(s0a.clone()))?;
s0i = 8i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "NULL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "BOOLEAN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "INT", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LONG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "DOUBLE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "STRING", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LIST", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "OBJECT", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILcom/typesafe/config/ConfigValueType;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/typesafe/config/ConfigValueType;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "forInt", descriptor: "(I)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forValue", descriptor: "(Lcom/typesafe/config/ConfigValue;)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NULL", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "BOOLEAN", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "INT", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LONG", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "DOUBLE", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "STRING", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LIST", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "OBJECT", descriptor: "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "configType", descriptor: "Lcom/typesafe/config/ConfigValueType;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;>;"), annotations: &[] },
    record: &[],
};
