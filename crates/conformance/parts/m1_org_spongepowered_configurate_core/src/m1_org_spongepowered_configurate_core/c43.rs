#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/ConfigurationLoader", "defaultOptions", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/loader/ConfigurationLoader", "load", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/ConfigurationLoader",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ConfigurationNodeFactory"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "load", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/ConfigurationOptions;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "loadToReference", descriptor: "()Lorg/spongepowered/configurate/reference/ConfigurationReference;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lorg/spongepowered/configurate/reference/ConfigurationReference<TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "save", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canLoad", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canSave", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<N::Lorg/spongepowered/configurate/ConfigurationNode;>Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNodeFactory<TN;>;"), annotations: &[] },
    record: &[],
};
