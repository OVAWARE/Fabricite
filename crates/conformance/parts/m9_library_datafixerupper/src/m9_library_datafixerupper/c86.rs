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
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Decoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/datafixers/util/Pair", name: "getFirst", descriptor: "()Ljava/lang/Object;" }, vec![]);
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
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/Dynamic", "getOps", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "com/mojang/serialization/Dynamic", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Decoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Decoder", "decode", "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/datafixers/util/Pair", name: "getFirst", descriptor: "()Ljava/lang/Object;" }, vec![]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("com/mojang/serialization/Decoder$Terminal", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/Decoder", name: "parse", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("com/mojang/serialization/Decoder$Boxed", "decode", "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/Decoder", name: "decode", descriptor: "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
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
s0a = rt.make_lambda("com/mojang/serialization/Decoder$Simple", "decode", "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", Target::Outside { call: Call::Interface, owner: "com/mojang/serialization/Decoder", name: "parse", descriptor: "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/codecs/FieldDecoder")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c23::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/Decoder$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c130::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Decoder$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c106::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/mojang/serialization/Decoder$3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c94::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c86::m18, descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
s0a = rt.init("com/mojang/serialization/Decoder").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c86::m16, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/Decoder$5")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c53::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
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
    name: "com/mojang/serialization/Decoder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<TA;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;TT;)Lcom/mojang/serialization/DataResult<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Dynamic<TT;>;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<TA;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/Dynamic<TT;>;)Lcom/mojang/serialization/DataResult<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "terminal", descriptor: "()Lcom/mojang/serialization/Decoder$Terminal;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Decoder$Terminal<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "boxed", descriptor: "()Lcom/mojang/serialization/Decoder$Boxed;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Decoder$Boxed<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "simple", descriptor: "()Lcom/mojang/serialization/Decoder$Simple;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Decoder$Simple<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fieldOf", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/MapDecoder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/MapDecoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+Lcom/mojang/serialization/DataResult<+TB;>;>;)Lcom/mojang/serialization/Decoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/function/Function<-TA;+TB;>;)Lcom/mojang/serialization/Decoder<TB;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "promotePartial", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/serialization/Decoder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<Ljava/lang/String;>;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withLifecycle", descriptor: "(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Decoder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/Lifecycle;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofTerminal", descriptor: "(Lcom/mojang/serialization/Decoder$Terminal;)Lcom/mojang/serialization/Decoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder$Terminal<+TA;>;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofBoxed", descriptor: "(Lcom/mojang/serialization/Decoder$Boxed;)Lcom/mojang/serialization/Decoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder$Boxed<+TA;>;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofSimple", descriptor: "(Lcom/mojang/serialization/Decoder$Simple;)Lcom/mojang/serialization/Decoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder$Simple<+TA;>;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unit", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/MapDecoder;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(TA;)Lcom/mojang/serialization/MapDecoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unit", descriptor: "(Ljava/util/function/Supplier;)Lcom/mojang/serialization/MapDecoder;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/util/function/Supplier<TA;>;)Lcom/mojang/serialization/MapDecoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "error", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/Decoder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;>(Ljava/lang/String;)Lcom/mojang/serialization/Decoder<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$unit$0", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<A:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
