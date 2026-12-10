#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m5_library_datafixerupper::c108::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", "Lcom/mojang/serialization/DataResult;", &s1a)?.r();
s2a = l0a.clone();
s3a = l1a.clone();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", name: "lambda$add$1", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "getStringValue", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s3a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", name: "lambda$add$3", descriptor: "(Lcom/mojang/serialization/DataResult;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s2a.clone())])?.r();
s3a = s2a.clone(); 
s3a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/DynamicOps", name: "getStringValue", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s2a.clone())]);
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s3a = l2a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", name: "lambda$add$4", descriptor: "(Lcom/mojang/serialization/DataResult;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone())]);
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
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
s1a = l2a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "add", "(Ljava/lang/String;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", "Lcom/mojang/serialization/DataResult;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l2a.clone();
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "add", "(Ljava/lang/String;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "builder", "Lcom/mojang/serialization/DataResult;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s2a = l3a.clone();
s3a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/RecordBuilder$AbstractStringBuilder", "append", "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/RecordBuilder$AbstractStringBuilder",
    super_name: "com/mojang/serialization/RecordBuilder$AbstractBuilder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "append", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(Ljava/lang/String;TT;TR;)TR;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TT;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;TT;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<TT;>;Lcom/mojang/serialization/DataResult<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$4", descriptor: "(Lcom/mojang/serialization/DataResult;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$3", descriptor: "(Lcom/mojang/serialization/DataResult;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$2", descriptor: "(Ljava/lang/Object;Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$1", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$0", descriptor: "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>Lcom/mojang/serialization/RecordBuilder$AbstractBuilder<TT;TR;>;"), annotations: &[] },
    record: &[],
};
