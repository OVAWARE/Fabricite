#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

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
rt.enter(crate::m1_org_spongepowered_configurate_core::c185::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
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
s0a = rt.new_object("org/spongepowered/configurate/util/MapFactories$DefaultFactory$1")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UNORDERED"));
s3i = 0i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c182::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "UNORDERED", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/util/MapFactories$DefaultFactory$2")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("SORTED_NATURAL"));
s3i = 1i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c183::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "SORTED_NATURAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/util/MapFactories$DefaultFactory$3")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("INSERTION_ORDERED"));
s3i = 2i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c184::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "INSERTION_ORDERED", Value::R(s0a.clone()))?;
s0i = 3i32;
s0a = rt.new_ref_array("org/spongepowered/configurate/util/MapFactories$DefaultFactory", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "UNORDERED", "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "SORTED_NATURAL", "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "INSERTION_ORDERED", "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("org/spongepowered/configurate/util/MapFactories$DefaultFactory", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/MapFactories$DefaultFactory",
    super_name: "java/lang/Enum",
    interfaces: &["org/spongepowered/configurate/util/MapFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILorg/spongepowered/configurate/util/MapFactories$1;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNORDERED", descriptor: "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_NATURAL", descriptor: "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "INSERTION_ORDERED", descriptor: "Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4420, signature: Some("Ljava/lang/Enum<Lorg/spongepowered/configurate/util/MapFactories$DefaultFactory;>;Lorg/spongepowered/configurate/util/MapFactory;"), annotations: &[] },
    record: &[],
};
