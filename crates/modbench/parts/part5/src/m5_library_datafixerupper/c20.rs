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
rt.invoke(Call::Special, "java/lang/Record", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/codecs/UnboundedMapCodec", "keyCodec", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/UnboundedMapCodec", "elementCodec", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "getMap", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "setLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/UnboundedMapCodec", name: "lambda$decode$0", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c20::m9, descriptor: "(Ljava/lang/Object;Ljava/util/Map;)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = l2a.clone();
s3a = l2a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "mapBuilder", "()Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/UnboundedMapCodec", "encode", "(Ljava/util/Map;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/RecordBuilder", "build", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/UnboundedMapCodec", "keyCodec", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/UnboundedMapCodec", "elementCodec", "Lcom/mojang/serialization/Codec;", &s1a)?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("UnboundedMapCodec[\u{1} -> \u{1}]", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["keyCodec", "elementCodec"], &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["keyCodec", "elementCodec"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/UnboundedMapCodec", "keyCodec", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/UnboundedMapCodec", "elementCodec", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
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
s1a = rt.check_cast(s1a.take(), "java/util/Map")?;
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/UnboundedMapCodec", "encode", "(Ljava/util/Map;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/UnboundedMapCodec", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/UnboundedMapCodec",
    super_name: "java/lang/Record",
    interfaces: &["com/mojang/serialization/codecs/BaseMapCodec", "com/mojang/serialization/Codec"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Codec<TK;>;Lcom/mojang/serialization/Codec<TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<Ljava/util/Map<TK;TV;>;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/util/Map;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keyCodec", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "elementCodec", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$1", descriptor: "(Ljava/lang/Object;Ljava/util/Map;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$0", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "keyCodec", descriptor: "Lcom/mojang/serialization/Codec;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/Codec<TK;>;"), annotations: &[] } }, FieldInfo { name: "elementCodec", descriptor: "Lcom/mojang/serialization/Codec;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/Codec<TV;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Record;Lcom/mojang/serialization/codecs/BaseMapCodec<TK;TV;>;Lcom/mojang/serialization/Codec<Ljava/util/Map<TK;TV;>;>;"), annotations: &[] },
    record: &[("keyCodec", "Lcom/mojang/serialization/Codec;", Some("Lcom/mojang/serialization/Codec<TK;>;")), ("elementCodec", "Lcom/mojang/serialization/Codec;", Some("Lcom/mojang/serialization/Codec<TV;>;"))],
};
