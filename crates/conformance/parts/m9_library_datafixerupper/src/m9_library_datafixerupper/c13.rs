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
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$function", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f2", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f3", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f4", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c123::m0, &[Value::R(s0a.clone())])?;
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
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m8, &[]))?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$function", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s1a)?.r();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s1a)?.r();
s2a = l1a.clone();
s3a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f1", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s2a)?.r();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s2a)?.r();
s3a = l1a.clone();
s4a = l2a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f2", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s5a = l2a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f3", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s4a)?.r();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s4a)?.r();
s5a = l1a.clone();
s6a = l2a.clone();
s4a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s5a = l0a.clone();
s5a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f4", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s5a)?.r();
s5a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s5a)?.r();
s6a = l1a.clone();
s7a = l2a.clone();
s5a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "decode", "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", &[Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/DataResult$Instance", "ap4", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m0, &[Value::R(s0a.clone())]))?.r();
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
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$function", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f1", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f2", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f3", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f4", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s4a = l1a.clone();
s3a = rt.invoke(Call::Interface, "com/mojang/serialization/MapDecoder", "keys", "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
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
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$function", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s0a)?.r();
s0a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f1", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s1a)?.r();
s1a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s1a)?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f2", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s2a)?.r();
s2a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s2a)?.r();
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f3", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s3a)?.r();
s3a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s3a)?.r();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7", "val$f4", "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", &s4a)?.r();
s4a = rt.get_field("com/mojang/serialization/codecs/RecordCodecBuilder", "decoder", "Lcom/mojang/serialization/MapDecoder;", &s4a)?.r();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s0a = rt.concat("\u{1} * \u{1} * \u{1} * \u{1} * \u{1}", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone())), (b'L', Value::R(s2a.clone())), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/codecs/RecordCodecBuilder$Instance$7",
    super_name: "com/mojang/serialization/MapDecoder$Implementation",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;Lcom/mojang/serialization/codecs/RecordCodecBuilder;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lcom/mojang/serialization/MapLike;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lcom/mojang/serialization/MapLike<TT;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keys", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Ljava/util/stream/Stream;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$function", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$f1", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$f2", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$f3", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$f4", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/mojang/serialization/codecs/RecordCodecBuilder$Instance;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/mojang/serialization/MapDecoder$Implementation<TR;>;"), annotations: &[] },
    record: &[],
};
