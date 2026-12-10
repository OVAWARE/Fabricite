#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l2a.clone();
s2a = l1a.clone();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "empty", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Encoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/codecs/FieldEncoder")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
rt.enter(crate::m5_library_datafixerupper::c32::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
s0a = rt.new_object("com/mojang/serialization/Encoder$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c96::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/Encoder$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c59::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Encoder$4")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c89::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Encoder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(TA;Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encodeStart", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TA;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapEncoder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapEncoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TB;+TA;>;)Lcom/mojang/serialization/Encoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatComap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Encoder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TB;+Lcom/mojang/serialization/DataResult<+TA;>;>;)Lcom/mojang/serialization/Encoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Encoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Encoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Lcom/mojang/serialization/MapEncoder;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>()Lcom/mojang/serialization/MapEncoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "error", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/Encoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/lang/String;)Lcom/mojang/serialization/Encoder<TA;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<A:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
