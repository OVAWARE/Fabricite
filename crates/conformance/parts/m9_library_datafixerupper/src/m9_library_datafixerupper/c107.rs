#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "compressMaps", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "getList", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c107::m9, descriptor: "()Ljava/lang/String;", is_static: true }, vec![]);
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "compressor", "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/KeyCompressor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/function/Consumer")?;
s1a = l5a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Interface, owner: "java/util/List", name: "add", descriptor: "(Ljava/lang/Object;)Z" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("com/mojang/serialization/MapDecoder$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l5a.clone();
s4a = l4a.clone();
rt.enter(crate::m9_library_datafixerupper::c122::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l6a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
104 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "getMap", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "setLifecycle", "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/MapDecoder", name: "lambda$compressedDecode$1", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapDecoder$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c129::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.new_object("com/mojang/serialization/MapDecoder$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c116::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/MapDecoder$4")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c48::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("Input is not a list"));
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/MapDecoder",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/Keyable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lcom/mojang/serialization/MapLike<TT;>;)Lcom/mojang/serialization/DataResult<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compressedDecode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compressor", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/KeyCompressor;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Lcom/mojang/serialization/KeyCompressor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "decoder", descriptor: "()Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+TB;>;>;)Lcom/mojang/serialization/MapDecoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+TB;>;)Lcom/mojang/serialization/MapDecoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ap", descriptor: "(Lcom/mojang/serialization/MapDecoder;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/MapDecoder<Ljava/util/function/Function<-TA;+TE;>;>;)Lcom/mojang/serialization/MapDecoder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/MapDecoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compressedDecode$1", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$compressedDecode$0", descriptor: "()Ljava/lang/String;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<A:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/serialization/Keyable;"), annotations: &[] },
    record: &[],
};
