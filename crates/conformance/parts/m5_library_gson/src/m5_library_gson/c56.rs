#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor", "instanceCreator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor", "type", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor", "instanceCreator", "Lcom/google/gson/InstanceCreator;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "com/google/gson/InstanceCreator", "createInstance", "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/internal/ObjectConstructor"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/InstanceCreator;Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/InstanceCreator<TT;>;Ljava/lang/reflect/Type;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "construct", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TT;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "instanceCreator", descriptor: "Lcom/google/gson/InstanceCreator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/InstanceCreator<TT;>;"), annotations: &[] } }, FieldInfo { name: "type", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] },
    record: &[],
};
