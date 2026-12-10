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
rt.put_field("com/mojang/serialization/codecs/EitherCodec", "first", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/EitherCodec", "second", &s0a, Value::R(s1a.clone()))?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "first", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c11::m13, descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "isSuccess", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "second", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c11::m12, descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "isSuccess", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
69 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "hasResultOrPartial", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 80; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
80 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "hasResultOrPartial", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 93; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
93 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c11::m11, descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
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
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/EitherCodec", name: "lambda$encode$3", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]);
s2a = l0a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/EitherCodec", name: "lambda$encode$4", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Either", "map", "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = calcite_modkit::jdk::record_method(rt, "toString", &["first", "second"], &[Value::R(s0a.clone())])?.r();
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
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["first", "second"], &[Value::R(s0a.clone())])?.i();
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
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["first", "second"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "first", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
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
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "second", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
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
s1a = rt.check_cast(s1a.take(), "com/mojang/datafixers/util/Either")?;
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/EitherCodec", "encode", "(Lcom/mojang/datafixers/util/Either;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "second", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s1a = l3a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
s0a = rt.get_field("com/mojang/serialization/codecs/EitherCodec", "first", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s1a = l3a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "error", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseThrow", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/DataResult$Error")?;
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "message", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "error", "()Ljava/util/Optional;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/util/Optional", "orElseThrow", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/mojang/serialization/DataResult$Error")?;
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Error", "message", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("Failed to parse either. First: \u{1}; Second: \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c165::m11, descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "mapFirst", "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Pair;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c165::m10, descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "mapFirst", "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Pair;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/EitherCodec",
    super_name: "java/lang/Record",
    interfaces: &["com/mojang/serialization/Codec"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/Codec;Lcom/mojang/serialization/Codec;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Codec<TF;>;Lcom/mojang/serialization/Codec<TS;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<Lcom/mojang/datafixers/util/Either<TF;TS;>;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Lcom/mojang/datafixers/util/Either;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/datafixers/util/Either<TF;TS;>;Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "second", descriptor: "()Lcom/mojang/serialization/Codec;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$encode$4", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$encode$3", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$2", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/serialization/DataResult;)Ljava/lang/String;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$1", descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$decode$0", descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "first", descriptor: "Lcom/mojang/serialization/Codec;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/Codec<TF;>;"), annotations: &[] } }, FieldInfo { name: "second", descriptor: "Lcom/mojang/serialization/Codec;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/Codec<TS;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>Ljava/lang/Record;Lcom/mojang/serialization/Codec<Lcom/mojang/datafixers/util/Either<TF;TS;>;>;"), annotations: &[] },
    record: &[("first", "Lcom/mojang/serialization/Codec;", Some("Lcom/mojang/serialization/Codec<TF;>;")), ("second", "Lcom/mojang/serialization/Codec;", Some("Lcom/mojang/serialization/Codec<TS;>;"))],
};
