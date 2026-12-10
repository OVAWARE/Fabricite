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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c76::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
if s1a.is_some() { pc = 19; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "empty", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
pc = 20; continue 'run;
}
19 => {
s1a = l2a.clone();
pc = 20; continue 'run;
}
20 => {
rt.put_field("com/mojang/serialization/Dynamic", "value", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/Dynamic")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/Dynamic", "ops", "Lcom/mojang/serialization/DynamicOps;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/mojang/serialization/Dynamic", "ops", "Lcom/mojang/serialization/DynamicOps;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = 1i32;
pc = 62; continue 'run;
}
61 => {
s0i = 0i32;
pc = 62; continue 'run;
}
62 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = 31i32;
s1i = l1i;
s0i = s0i.wrapping_mul(s1i);
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/Dynamic", "ops", "Lcom/mojang/serialization/DynamicOps;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("%s[%s]"));
s1i = 2i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/Dynamic", "ops", "Lcom/mojang/serialization/DynamicOps;", &s4a)?.r();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s4a)?.r();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "java/lang/String", "format", "(Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Dynamic")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/Dynamic", "ops", "Lcom/mojang/serialization/DynamicOps;", &s3a)?.r();
s4a = l1a.clone();
s5a = l0a.clone();
s5a = rt.get_field("com/mojang/serialization/Dynamic", "value", "Ljava/lang/Object;", &s5a)?.r();
s3a = rt.init("com/mojang/serialization/Dynamic").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c97::m36, &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]))?.r();
rt.enter(crate::m5_library_datafixerupper::c97::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "convertTo", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/Dynamic",
    super_name: "com/mojang/serialization/DynamicLike",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Function<-TT;+TT;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "castTyped", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TU;>;)Lcom/mojang/serialization/Dynamic<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cast", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TU;>;)TU;"), annotations: &[] }, default: None },
        MethodInfo { name: "merge", descriptor: "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/OptionalDynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Dynamic<*>;)Lcom/mojang/serialization/OptionalDynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "merge", descriptor: "(Lcom/mojang/serialization/Dynamic;Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/OptionalDynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Dynamic<*>;Lcom/mojang/serialization/Dynamic<*>;)Lcom/mojang/serialization/OptionalDynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMapValues", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/Map<Lcom/mojang/serialization/Dynamic<TT;>;Lcom/mojang/serialization/Dynamic<TT;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "updateMapValues", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Function<Lcom/mojang/datafixers/util/Pair<Lcom/mojang/serialization/Dynamic<*>;Lcom/mojang/serialization/Dynamic<*>;>;Lcom/mojang/datafixers/util/Pair<Lcom/mojang/serialization/Dynamic<*>;Lcom/mojang/serialization/Dynamic<*>;>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asNumber", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asString", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asBoolean", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lcom/mojang/serialization/Dynamic<TT;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMapOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<Lcom/mojang/serialization/Dynamic<TT;>;Lcom/mojang/serialization/Dynamic<TT;>;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asByteBufferOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/nio/ByteBuffer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asIntStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/IntStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asLongStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/LongStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/OptionalDynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/OptionalDynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getGeneric", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Lcom/mojang/serialization/Dynamic<*>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "update", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<*>;Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "updateGeneric", descriptor: "(Ljava/lang/Object;Ljava/util/function/Function;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;Ljava/util/function/Function<TT;TT;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "setFieldIfPresent", descriptor: "(Ljava/lang/String;Ljava/util/Optional;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/util/Optional<+Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "renameField", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/lang/String;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "replaceField", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/util/Optional;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/lang/String;Ljava/util/Optional<+Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "renameAndFixField", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/lang/String;Ljava/util/function/UnaryOperator<Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "getElement", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getElementGeneric", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "convert", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TR;>;)Lcom/mojang/serialization/Dynamic<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "into", descriptor: "(Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/function/Function<-Lcom/mojang/serialization/Dynamic<TT;>;+TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<+TA;>;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<TA;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "convert", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TS;>;Lcom/mojang/serialization/DynamicOps<TT;>;TS;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyField", descriptor: "(Lcom/mojang/serialization/Dynamic;Ljava/lang/String;Lcom/mojang/serialization/Dynamic;Ljava/lang/String;)Lcom/mojang/serialization/Dynamic;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/mojang/serialization/Dynamic<*>;Ljava/lang/String;Lcom/mojang/serialization/Dynamic<*>;Ljava/lang/String;)Lcom/mojang/serialization/Dynamic<*>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "copyAndFixField", descriptor: "(Lcom/mojang/serialization/Dynamic;Ljava/lang/String;Lcom/mojang/serialization/Dynamic;Ljava/lang/String;Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/Dynamic;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Dynamic<TT;>;Ljava/lang/String;Lcom/mojang/serialization/Dynamic<*>;Ljava/lang/String;Ljava/util/function/UnaryOperator<Lcom/mojang/serialization/Dynamic<TT;>;>;)Lcom/mojang/serialization/Dynamic<*>;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/CheckReturnValue;", values: &[] }] }, default: None },
        MethodInfo { name: "lambda$decode$17", descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$updateGeneric$16", descriptor: "(Ljava/lang/Object;Ljava/util/function/Function;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$update$15", descriptor: "(Ljava/lang/String;Ljava/util/function/Function;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$update$14", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$set$13", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/Dynamic;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$remove$12", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$get$11", descriptor: "(Ljava/lang/String;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$get$10", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asMapOpt$9", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asMapOpt$8", descriptor: "(Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Pair;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asStreamOpt$7", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asStreamOpt$6", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$updateMapValues$5", descriptor: "(Ljava/util/function/Function;Ljava/util/Map;)Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$updateMapValues$4", descriptor: "(Ljava/util/function/Function;Ljava/util/Map$Entry;)Lcom/mojang/datafixers/util/Pair;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapValues$3", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$getMapValues$2", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;Lcom/mojang/datafixers/util/Pair;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$merge$1", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$merge$0", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TT;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<T:Ljava/lang/Object;>Lcom/mojang/serialization/DynamicLike<TT;>;"), annotations: &[] },
    record: &[],
};
