#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectMapper$Factory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "get", descriptor: "(Lio/leangen/geantyref/TypeToken;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/objectmapping/ObjectMapper<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asTypeSerializer", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lorg/spongepowered/configurate/serialize/TypeSerializer<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
