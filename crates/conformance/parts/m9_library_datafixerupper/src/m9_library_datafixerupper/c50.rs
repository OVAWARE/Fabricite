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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(::calcite_conformance_m7_library_guava_33_6_0_jre::m7_library_guava_33_6_0_jre::c559::m48, &[]))?.r();
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("com/mojang/serialization/ListBuilder$Builder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/ListBuilder$Builder", "ops", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/ListBuilder$Builder", "builder", "Lcom/mojang/serialization/DataResult;", &s1a)?.r();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/collect/ImmutableList$Builder", name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;" }, vec![]);
s3a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/mojang/serialization/ListBuilder$Builder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.get_field("com/mojang/serialization/ListBuilder$Builder", "builder", "Lcom/mojang/serialization/DataResult;", &s0a)?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/ListBuilder$Builder", name: "lambda$build$3", descriptor: "(Ljava/lang/Object;Lcom/google/common/collect/ImmutableList$Builder;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(::calcite_conformance_m7_library_guava_33_6_0_jre::m7_library_guava_33_6_0_jre::c559::m48, &[]))?.r();
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("com/mojang/serialization/ListBuilder$Builder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/ListBuilder$Builder", "ops", "Lcom/mojang/serialization/DynamicOps;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "build", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "mergeToList", "(Ljava/lang/Object;Ljava/util/List;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/ListBuilder$Builder",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/ListBuilder"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "ops", descriptor: "()Lcom/mojang/serialization/DynamicOps;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withErrorsFrom", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<*>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$build$3", descriptor: "(Ljava/lang/Object;Lcom/google/common/collect/ImmutableList$Builder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withErrorsFrom$2", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/google/common/collect/ImmutableList$Builder;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withErrorsFrom$1", descriptor: "(Lcom/google/common/collect/ImmutableList$Builder;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$0", descriptor: "(Ljava/lang/Object;Lcom/google/common/collect/ImmutableList$Builder;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ops", descriptor: "Lcom/mojang/serialization/DynamicOps;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] } }, FieldInfo { name: "builder", descriptor: "Lcom/mojang/serialization/DataResult;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/mojang/serialization/DataResult<Lcom/google/common/collect/ImmutableList$Builder<TT;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/serialization/ListBuilder<TT;>;"), annotations: &[] },
    record: &[],
};
