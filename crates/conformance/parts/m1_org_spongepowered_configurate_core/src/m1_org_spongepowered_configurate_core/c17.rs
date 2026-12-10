#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/AutoValue_ConfigurationOptions")?;
s1a = s0a.clone(); 
s2a = rt.init("org/spongepowered/configurate/util/MapFactories").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c187::m4, &[]))?.r();
s3a = None;
s4a = rt.init("org/spongepowered/configurate/serialize/TypeSerializerCollection").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c158::m10, &[]))?.r();
s5a = None;
s6i = 1i32;
s7i = 1i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c4::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)])?;
rt.put_static("org/spongepowered/configurate/ConfigurationOptions$Lazy", "DEFAULTS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ConfigurationOptions$Lazy",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULTS", descriptor: "Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
