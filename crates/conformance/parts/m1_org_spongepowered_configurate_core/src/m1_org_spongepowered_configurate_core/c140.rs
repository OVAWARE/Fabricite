#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c148::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/serialize/FunctionScalarSerializer", "deserializer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/serialize/FunctionScalarSerializer", "serializer", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/serialize/FunctionScalarSerializer", "deserializer", "Lorg/spongepowered/configurate/util/CheckedFunction;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initType", "(Ljava/lang/reflect/Type;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/serialize/FunctionScalarSerializer", "serializer", "Ljava/util/function/BiFunction;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/FunctionScalarSerializer",
    super_name: "org/spongepowered/configurate/serialize/ScalarSerializer",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/util/CheckedFunction;Ljava/util/function/BiFunction;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/Object;TT;Lorg/spongepowered/configurate/serialize/SerializationException;>;Ljava/util/function/BiFunction<TT;Ljava/util/function/Predicate<Ljava/lang/Class<*>;>;Ljava/lang/Object;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Object;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/Object;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;Ljava/util/function/Predicate<Ljava/lang/Class<*>;>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "deserializer", descriptor: "Lorg/spongepowered/configurate/util/CheckedFunction;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lorg/spongepowered/configurate/util/CheckedFunction<Ljava/lang/Object;TT;Lorg/spongepowered/configurate/serialize/SerializationException;>;"), annotations: &[] } }, FieldInfo { name: "serializer", descriptor: "Ljava/util/function/BiFunction;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/function/BiFunction<TT;Ljava/util/function/Predicate<Ljava/lang/Class<*>;>;Ljava/lang/Object;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Lorg/spongepowered/configurate/serialize/ScalarSerializer<TT;>;"), annotations: &[] },
    record: &[],
};
