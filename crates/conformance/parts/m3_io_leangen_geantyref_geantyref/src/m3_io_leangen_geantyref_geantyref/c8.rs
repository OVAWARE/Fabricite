#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("An exact type is requested, but the type contains a type variable that cannot be resolved.\n   Variable: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern(" from "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("\n   Hint: This is usually caused by trying to get an exact type when a generic method with no given type parameters is involved."));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/UnresolvedTypeVariableException", "tv", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/UnresolvedTypeVariableException", "tv", "Ljava/lang/reflect/TypeVariable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/UnresolvedTypeVariableException",
    super_name: "java/lang/RuntimeException",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/TypeVariable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/reflect/TypeVariable<*>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getTypeVariable", descriptor: "()Ljava/lang/reflect/TypeVariable;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/lang/reflect/TypeVariable<*>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-1337450928967900324)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "tv", descriptor: "Ljava/lang/reflect/TypeVariable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/reflect/TypeVariable<*>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
