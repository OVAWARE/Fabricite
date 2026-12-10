#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 3i32;
rt.put_field("conf/ConfigConformance$Limits", "homes", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x3ff8000000000000);
rt.put_field("conf/ConfigConformance$Limits", "cooldown", &s0a, Value::D(s1d))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/ConfigConformance$Limits",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "homes", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }, FieldInfo { name: "cooldown", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x1, signature: None, annotations: &[] } }],
    annotations: &["Lorg/spongepowered/configurate/objectmapping/ConfigSerializable;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Lorg/spongepowered/configurate/objectmapping/ConfigSerializable;", values: &[] }] },
    record: &[],
};
