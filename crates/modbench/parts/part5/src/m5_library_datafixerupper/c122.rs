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
rt.put_field("com/mojang/serialization/MapDecoder$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/MapDecoder$1", "val$entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/MapDecoder$1", "val$compressor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$entries", "Ljava/util/List;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$compressor", "Lcom/mojang/serialization/KeyCompressor;", &s1a)?.r();
s2a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/mojang/serialization/KeyCompressor", "compress", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$entries", "Ljava/util/List;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$compressor", "Lcom/mojang/serialization/KeyCompressor;", &s1a)?.r();
s2a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/mojang/serialization/KeyCompressor", "compress", "(Ljava/lang/String;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$entries", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/util/stream/IntStream", "range", "(II)Ljava/util/stream/IntStream;", &[Value::I(s0i), Value::I(s1i)])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$compressor", "Lcom/mojang/serialization/KeyCompressor;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/MapDecoder$1", "val$entries", "Ljava/util/List;", &s2a)?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c122::m5, descriptor: "(Lcom/mojang/serialization/KeyCompressor;Ljava/util/List;I)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "mapToObj", "(Ljava/util/function/IntFunction;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", Target::Mod { code: crate::m5_library_datafixerupper::c122::m4, descriptor: "(Lcom/mojang/datafixers/util/Pair;)Z", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "filter", "(Ljava/util/function/Predicate;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getSecond", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/KeyCompressor", "decompress", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l1a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/MapDecoder$1",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/MapLike"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/MapDecoder;Ljava/util/List;Lcom/mojang/serialization/KeyCompressor;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)TT;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/Nullable;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)TT;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/Nullable;", values: &[] }] }, default: None },
        MethodInfo { name: "entries", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<TT;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$entries$1", descriptor: "(Lcom/mojang/datafixers/util/Pair;)Z", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$entries$0", descriptor: "(Lcom/mojang/serialization/KeyCompressor;Ljava/util/List;I)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$entries", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$compressor", descriptor: "Lcom/mojang/serialization/KeyCompressor;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/mojang/serialization/MapDecoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lcom/mojang/serialization/MapLike<TT;>;"), annotations: &[] },
    record: &[],
};
