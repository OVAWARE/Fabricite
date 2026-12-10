#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/RecordBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createString", "(Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/RecordBuilder", "add", "(Ljava/lang/Object;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/RecordBuilder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "ops", descriptor: "()Lcom/mojang/serialization/DynamicOps;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;TT;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withErrorsFrom", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/mojang/serialization/DataResult<*>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "setLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TT;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Lcom/mojang/serialization/Encoder;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/String;TE;Lcom/mojang/serialization/Encoder<TE;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
