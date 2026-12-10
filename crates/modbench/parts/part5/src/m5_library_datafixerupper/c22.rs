#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/serialization/codecs/RecordCodecBuilder")?;
return Ok(Value::R(s0a.clone()));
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder", "getter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$Instance")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c12::m0, &[Value::R(s1a.clone())])?;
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
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c22::m18, descriptor: "(Lcom/mojang/serialization/MapCodec;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true }, vec![Value::R(s3a.clone())]);
s4a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c22::m17, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s2a.clone())]);
s3a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c22::m16, descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true }, vec![]);
s4a = l0a.clone();
s4a = rt.init("com/mojang/serialization/Decoder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c86::m15, &[Value::R(s4a.clone())]))?.r();
rt.enter(crate::m5_library_datafixerupper::c22::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c22::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/kinds/App")?;
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c22::m12, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/MapCodec", "codec", "()Lcom/mojang/serialization/Codec;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c22::m2, &[]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/kinds/App")?;
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c22::m12, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/mojang/serialization/codecs/RecordCodecBuilder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c22::m0, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = rt.new_object("com/mojang/serialization/codecs/RecordCodecBuilder$2")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c35::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/mojang/serialization/Encoder").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c61::m6, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/RecordCodecBuilder",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/App"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "unbox", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TF;>;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Lcom/mojang/serialization/MapDecoder;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/function/Function<TO;TF;>;Ljava/util/function/Function<TO;Lcom/mojang/serialization/MapEncoder<TF;>;>;Lcom/mojang/serialization/MapDecoder<TF;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "instance", descriptor: "()Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>()Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/util/function/Function;Ljava/lang/String;Lcom/mojang/serialization/Codec;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(Ljava/util/function/Function<TO;TF;>;Ljava/lang/String;Lcom/mojang/serialization/Codec<TF;>;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/util/function/Function;Lcom/mojang/serialization/MapCodec;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(Ljava/util/function/Function<TO;TF;>;Lcom/mojang/serialization/MapCodec<TF;>;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "point", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(TF;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stable", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(TF;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "deprecated", descriptor: "(Ljava/lang/Object;I)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(TF;I)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "point", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>(TF;Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Codec;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance<TO;>;+Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TO;>;>;)Lcom/mojang/serialization/Codec<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapCodec", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance<TO;>;+Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TO;>;>;)Lcom/mojang/serialization/MapCodec<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "dependent", descriptor: "(Ljava/util/function/Function;Lcom/mojang/serialization/MapEncoder;Ljava/util/function/Function;)Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<TO;TE;>;Lcom/mojang/serialization/MapEncoder<TE;>;Ljava/util/function/Function<-TF;+Lcom/mojang/serialization/MapDecoder<TE;>;>;)Lcom/mojang/serialization/codecs/RecordCodecBuilder<TO;TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/serialization/MapCodec;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<O:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TO;>;)Lcom/mojang/serialization/MapCodec<TO;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$dependent$5", descriptor: "(Lcom/mojang/serialization/MapEncoder;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$point$4", descriptor: "(Lcom/mojang/serialization/Lifecycle;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$point$3", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$point$2", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$point$1", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$of$0", descriptor: "(Lcom/mojang/serialization/MapCodec;Ljava/lang/Object;)Lcom/mojang/serialization/MapEncoder;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "getter", descriptor: "Ljava/util/function/Function;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/function/Function<TO;TF;>;"), annotations: &[] } }, FieldInfo { name: "encoder", descriptor: "Ljava/util/function/Function;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/function/Function<TO;Lcom/mojang/serialization/MapEncoder<TF;>;>;"), annotations: &[] } }, FieldInfo { name: "decoder", descriptor: "Lcom/mojang/serialization/MapDecoder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/MapDecoder<TF;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<O:Ljava/lang/Object;F:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/serialization/codecs/RecordCodecBuilder$Mu<TO;>;TF;>;"), annotations: &[] },
    record: &[],
};
