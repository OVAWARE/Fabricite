#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("org/spongepowered/configurate/ConfigurationOptions").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c18::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNodeFactory", "defaultOptions", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNodeFactory", "createNode", "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ConfigurationNodeFactory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "defaultOptions", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/ConfigurationOptions;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Lorg/spongepowered/configurate/util/CheckedConsumer;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/util/CheckedConsumer<TN;TE;>;)TN;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNode", descriptor: "(Lorg/spongepowered/configurate/ConfigurationOptions;Lorg/spongepowered/configurate/util/CheckedConsumer;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationOptions;Lorg/spongepowered/configurate/util/CheckedConsumer<TN;TE;>;)TN;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<TV;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<TV;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$7", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$6", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$5", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$4", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$3", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$2", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/util/Map$Entry;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$1", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$0", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/util/Map$Entry;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("<N::Lorg/spongepowered/configurate/ConfigurationNode;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
