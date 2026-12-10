#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = Some(rt.intern("Welcome"));
rt.put_field("conf/ConfigConformance$Settings", "greeting", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 20i32;
rt.put_field("conf/ConfigConformance$Settings", "maxPlayers", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("conf/ConfigConformance$Settings", "enabled", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("overworld"));
s4a = Some(rt.intern("nether"));
s3a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("conf/ConfigConformance$Settings", "worlds", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedHashMap")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("tp"));
s4i = 5i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s3a = rt.invoke(Call::Static, "java/util/Map", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("conf/ConfigConformance$Settings", "costs", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("conf/ConfigConformance$Limits")?;
s2a = s1a.clone(); 
rt.enter(crate::m4_conformance::c0::m0, &[Value::R(s2a.clone())])?;
rt.put_field("conf/ConfigConformance$Settings", "limits", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/ConfigConformance$Settings",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "greeting", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Lorg/spongepowered/configurate/objectmapping/meta/Comment;", values: &[("value", AnnotationValue::Str("Shown to players on join"))] }] } }, FieldInfo { name: "maxPlayers", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Lorg/spongepowered/configurate/objectmapping/meta/Setting;", values: &[("value", AnnotationValue::Str("max-players"))] }] } }, FieldInfo { name: "enabled", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "worlds", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x1, signature: Some("Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "costs", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x1, signature: Some("Ljava/util/Map<Ljava/lang/String;Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "limits", descriptor: "Lconf/ConfigConformance$Limits;", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &["Lorg/spongepowered/configurate/objectmapping/ConfigSerializable;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Lorg/spongepowered/configurate/objectmapping/ConfigSerializable;", values: &[] }] },
    record: &[],
};
