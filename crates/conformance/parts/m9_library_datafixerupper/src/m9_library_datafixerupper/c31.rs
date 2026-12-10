#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$fEncoder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e2", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v2", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e3", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l8a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v3", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l9a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e4", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l10a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v4", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c121::m0, &[Value::R(s0a.clone())])?;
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$fEncoder", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("com/mojang/datafixers/util/Function4", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c31::m4, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s1a.clone())]);
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e1", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v1", "Ljava/lang/Object;", &s1a)?.r();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e2", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v2", "Ljava/lang/Object;", &s1a)?.r();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e3", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v3", "Ljava/lang/Object;", &s1a)?.r();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e4", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$v4", "Ljava/lang/Object;", &s1a)?.r();
s2a = l2a.clone();
s3a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "encode", "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = l3a.clone();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 5i32;
s0a = rt.new_ref_array("java/util/stream/Stream", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$fEncoder", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e1", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e2", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e3", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e4", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapEncoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/stream/Stream", "of", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "flatMap", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$fEncoder", "Lcom/mojang/serialization/MapEncoder;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e1", "Lcom/mojang/serialization/MapEncoder;", &s1a)?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e2", "Lcom/mojang/serialization/MapEncoder;", &s2a)?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e3", "Lcom/mojang/serialization/MapEncoder;", &s3a)?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8", "val$e4", "Lcom/mojang/serialization/MapEncoder;", &s4a)?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("\u{1} * \u{1} * \u{1} * \u{1} * \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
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
    name: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance$8",
    super_name: "com/mojang/serialization/MapEncoder$Implementation",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;Lcom/mojang/serialization/MapEncoder;Lcom/mojang/serialization/MapEncoder;Ljava/lang/Object;Lcom/mojang/serialization/MapEncoder;Ljava/lang/Object;Lcom/mojang/serialization/MapEncoder;Ljava/lang/Object;Lcom/mojang/serialization/MapEncoder;Ljava/lang/Object;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "encode", descriptor: "(Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/RecordBuilder;)Lcom/mojang/serialization/RecordBuilder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(TR;Lcom/mojang/serialization/DynamicOps<TT;>;Lcom/mojang/serialization/RecordBuilder<TT;>;)Lcom/mojang/serialization/RecordBuilder<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keys", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$encode$0", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$fEncoder", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$e1", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$v1", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$e2", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$v2", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$e3", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$v3", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$e4", descriptor: "Lcom/mojang/serialization/MapEncoder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$v4", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/mojang/serialization/MapEncoder$Implementation<TR;>;"), annotations: &[] },
    record: &[],
};
