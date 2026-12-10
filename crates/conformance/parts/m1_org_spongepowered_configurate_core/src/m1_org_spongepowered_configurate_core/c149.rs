#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/BooleanSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c133::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "BOOLEAN", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/StringSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c152::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/CharSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c134::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "CHAR", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/EnumValueSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c138::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "ENUM", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/PatternSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c147::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "PATTERN", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/UriSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c159::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "URI", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/UrlSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c160::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "URL", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/UuidSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c161::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "UUID", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "BYTE", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "BYTE", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "SHORT", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "SHORT", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "INTEGER", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "INTEGER", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "LONG", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "LONG", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "FLOAT", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "FLOAT", Value::R(s0a.clone()))?;
s0a = rt.get_static("org/spongepowered/configurate/serialize/NumericSerializers", "DOUBLE", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
rt.put_static("org/spongepowered/configurate/serialize/Scalars", "DOUBLE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/Scalars",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BOOLEAN", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Boolean;>;"), annotations: &[] } }, FieldInfo { name: "STRING", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "CHAR", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Character;>;"), annotations: &[] } }, FieldInfo { name: "ENUM", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Enum<*>;>;"), annotations: &[] } }, FieldInfo { name: "PATTERN", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/util/regex/Pattern;>;"), annotations: &[] } }, FieldInfo { name: "URI", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/net/URI;>;"), annotations: &[] } }, FieldInfo { name: "URL", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/net/URL;>;"), annotations: &[] } }, FieldInfo { name: "UUID", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "BYTE", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Byte;>;"), annotations: &[] } }, FieldInfo { name: "SHORT", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Short;>;"), annotations: &[] } }, FieldInfo { name: "INTEGER", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "LONG", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Long;>;"), annotations: &[] } }, FieldInfo { name: "FLOAT", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Float;>;"), annotations: &[] } }, FieldInfo { name: "DOUBLE", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Double;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
