#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/CommentedConfigurationNodeImpl")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
s4a = l0a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c11::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/CommentedConfigurationNode",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/CommentedConfigurationNodeIntermediary"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "factory", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNodeFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lorg/spongepowered/configurate/ConfigurationNodeFactory<Lorg/spongepowered/configurate/CommentedConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "()Lorg/spongepowered/configurate/CommentedConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "(Lorg/spongepowered/configurate/util/CheckedConsumer;)Lorg/spongepowered/configurate/CommentedConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/util/CheckedConsumer<-Lorg/spongepowered/configurate/CommentedConfigurationNode;TE;>;)Lorg/spongepowered/configurate/CommentedConfigurationNode;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/CommentedConfigurationNode;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "root", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;Lorg/spongepowered/configurate/util/CheckedConsumer;)Lorg/spongepowered/configurate/CommentedConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationOptions;Lorg/spongepowered/configurate/util/CheckedConsumer<-Lorg/spongepowered/configurate/CommentedConfigurationNode;TE;>;)Lorg/spongepowered/configurate/CommentedConfigurationNode;^TE;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/CommentedConfigurationNodeIntermediary<Lorg/spongepowered/configurate/CommentedConfigurationNode;>;"), annotations: &[] },
    record: &[],
};
