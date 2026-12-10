#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$unbox", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$o", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$getter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m5_library_datafixerupper::c121::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$unbox", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s1a)?.r();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "encoder", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$o", "Ljava/lang/Object;", &s2a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/mojang/serialization/MapEncoder")?;
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "encoder", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "encoder", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$getter", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "val$o", "Ljava/lang/Object;", &s2a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "encoder", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9", "encoder", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("\u{1}[mapped]", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance$9",
    super_name: "com/mojang/serialization/MapEncoder$Implementation",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Ljava/lang/Object;Ljava/util/function/Function;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(TR;Lcom/mojang/serialization/DynamicOps<TU;>;Lcom/mojang/serialization/RecordBuilder<TU;>;)Lcom/mojang/serialization/RecordBuilder<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keys", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TU;>;)Ljava/util/stream/Stream<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "encoder", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/MapEncoder<TT;>;"), annotations: &[] } }, FieldInfo { name: "val$unbox", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$o", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$getter", descriptor: "Ljava/util/function/Function;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/mojang/serialization/MapEncoder$Implementation<TR;>;"), annotations: &[] },
    record: &[],
};
