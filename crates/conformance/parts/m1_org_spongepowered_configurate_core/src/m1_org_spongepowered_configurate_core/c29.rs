#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/RepresentationHint",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "of", descriptor: "(Ljava/lang/String;Ljava/lang/Class;)Lorg/spongepowered/configurate/RepresentationHint;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/String;Ljava/lang/Class<TV;>;)Lorg/spongepowered/configurate/RepresentationHint<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/String;Lio/leangen/geantyref/TypeToken;)Lorg/spongepowered/configurate/RepresentationHint;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/String;Lio/leangen/geantyref/TypeToken<TV;>;)Lorg/spongepowered/configurate/RepresentationHint<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lorg/spongepowered/configurate/RepresentationHint$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>()Lorg/spongepowered/configurate/RepresentationHint$Builder<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "identifier", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueType", descriptor: "()Lio/leangen/geantyref/TypeToken;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lio/leangen/geantyref/TypeToken<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "defaultValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "inheritable", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/auto/value/AutoValue;"],
    meta: Meta { access: 0x421, signature: Some("<V:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
