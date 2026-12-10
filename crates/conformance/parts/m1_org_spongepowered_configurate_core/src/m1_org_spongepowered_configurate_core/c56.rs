#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer", "INSTANCE", "Lorg/spongepowered/configurate/objectmapping/RecordFieldDiscoverer;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer", "EMPTY_CONSTRUCTOR_INSTANCE", "Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/FieldDiscoverer",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "record", descriptor: "()Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "object", descriptor: "(Lorg/spongepowered/configurate/util/CheckedFunction;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Supplier<Ljava/lang/Object;>;Lorg/spongepowered/configurate/serialize/SerializationException;>;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "object", descriptor: "(Lorg/spongepowered/configurate/util/CheckedFunction;Ljava/lang/String;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Supplier<Ljava/lang/Object;>;Lorg/spongepowered/configurate/serialize/SerializationException;>;Ljava/lang/String;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyConstructorObject", descriptor: "()Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "discover", descriptor: "(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/reflect/AnnotatedType;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$FieldCollector<TI;TV;>;)Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<TI;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<I:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
