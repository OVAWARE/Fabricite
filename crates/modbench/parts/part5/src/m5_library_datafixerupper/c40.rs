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
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/stream/Stream", "builder", "()Ljava/util/stream/Stream$Builder;", &[])?.r();
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "failed", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/mojang/serialization/codecs/ListCodec$DecoderState", "INITIAL_RESULT", "Lcom/mojang/serialization/DataResult;")?.r();
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "result", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "ops", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "totalCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "totalCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s1a)?.r();
s1i = rt.get_field("com/mojang/serialization/codecs/ListCodec", "maxSize", "I", &s1a)?.i();
if s0i < s1i { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "failed", "Ljava/util/stream/Stream$Builder;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s0a)?.r();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec", "elementCodec", "Lcom/mojang/serialization/Codec;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "ops", "Lcom/mojang/serialization/DynamicOps;", &s1a)?.r();
s2a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/Codec", "decode", "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "error", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/ListCodec$DecoderState", name: "lambda$accept$0", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DataResult$Error;)V" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
rt.invoke(Call::Virtual, "java/util/Optional", "ifPresent", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "resultOrPartial", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/codecs/ListCodec$DecoderState", name: "lambda$accept$1", descriptor: "(Lcom/mojang/datafixers/util/Pair;)V" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "java/util/Optional", "ifPresent", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "result", "Lcom/mojang/serialization/DataResult;", &s1a)?.r();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c40::m4, descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Unit;", is_static: true }, vec![]);
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "result", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s1a)?.r();
s1i = rt.get_field("com/mojang/serialization/codecs/ListCodec", "minSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 36; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", "Ljava/util/List;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/ListCodec", "createTooShortError", "(I)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "ops", "Lcom/mojang/serialization/DynamicOps;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "failed", "Ljava/util/stream/Stream$Builder;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "build", "()Ljava/util/stream/Stream;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createList", "(Ljava/util/stream/Stream;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/List", "copyOf", "(Ljava/util/Collection;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "totalCount", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s1a)?.r();
s1i = rt.get_field("com/mojang/serialization/codecs/ListCodec", "maxSize", "I", &s1a)?.i();
if s0i <= s1i { pc = 96; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "this$0", "Lcom/mojang/serialization/codecs/ListCodec;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "totalCount", "I", &s2a)?.i();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/codecs/ListCodec", "createTooLongError", "(I)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "result", &s0a, Value::R(s1a.clone()))?;
pc = 96; continue 'run;
}
96 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "result", "Lcom/mojang/serialization/DataResult;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c40::m3, descriptor: "(Lcom/mojang/datafixers/util/Pair;Lcom/mojang/datafixers/util/Unit;)Lcom/mojang/datafixers/util/Pair;", is_static: true }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "map", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "setPartial", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "elements", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Pair", "getFirst", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/ListCodec$DecoderState", "failed", "Ljava/util/stream/Stream$Builder;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream$Builder", "add", "(Ljava/lang/Object;)Ljava/util/stream/Stream$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/datafixers/util/Unit", "INSTANCE", "Lcom/mojang/datafixers/util/Unit;")?.r();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/mojang/serialization/codecs/ListCodec$DecoderState", "INITIAL_RESULT", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/ListCodec$DecoderState",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/codecs/ListCodec;Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<Ljava/util/List<TE;>;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$build$3", descriptor: "(Lcom/mojang/datafixers/util/Pair;Lcom/mojang/datafixers/util/Unit;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$accept$2", descriptor: "(Lcom/mojang/datafixers/util/Unit;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/datafixers/util/Unit;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$accept$1", descriptor: "(Lcom/mojang/datafixers/util/Pair;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$accept$0", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DataResult$Error;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INITIAL_RESULT", descriptor: "Lcom/mojang/serialization/DataResult;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Unit;>;"), annotations: &[] } }, FieldInfo { name: "ops", descriptor: "Lcom/mojang/serialization/DynamicOps;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] } }, FieldInfo { name: "elements", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<TE;>;"), annotations: &[] } }, FieldInfo { name: "failed", descriptor: "Ljava/util/stream/Stream$Builder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/stream/Stream$Builder<TT;>;"), annotations: &[] } }, FieldInfo { name: "result", descriptor: "Lcom/mojang/serialization/DataResult;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Unit;>;"), annotations: &[] } }, FieldInfo { name: "totalCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/mojang/serialization/codecs/ListCodec;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
