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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/ints/Int2ObjectArrayMap")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m11_library_fastutil::m11_library_fastutil::c6987::m1, &[Value::R(s2a.clone())])?;
rt.put_field("com/mojang/serialization/KeyCompressor", "decompress", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2IntArrayMap")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m11_library_fastutil::m11_library_fastutil::c9926::m1, &[Value::R(s2a.clone())])?;
rt.put_field("com/mojang/serialization/KeyCompressor", "compress", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2IntArrayMap")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m11_library_fastutil::m11_library_fastutil::c9926::m1, &[Value::R(s2a.clone())])?;
rt.put_field("com/mojang/serialization/KeyCompressor", "compressString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/KeyCompressor", "ops", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compressString", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1i = -1i32;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "defaultReturnValue", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/KeyCompressor", name: "lambda$new$1", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)V" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
rt.invoke(Call::Interface, "java/util/stream/Stream", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/KeyCompressor", "compress", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s1a)?.r();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/mojang/serialization/KeyCompressor", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "decompress", "Lit/unimi/dsi/fastutil/ints/Int2ObjectMap;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compressString", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 33; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/KeyCompressor", "ops", "Lcom/mojang/serialization/DynamicOps;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "createString", "(Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/mojang/serialization/KeyCompressor", "compress", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 34; continue 'run;
}
33 => {
s0i = l2i;
pc = 34; continue 'run;
}
34 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compress", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "getInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0i = rt.get_field("com/mojang/serialization/KeyCompressor", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compress", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 13; continue 'run;
}
13 => {
return Ok(Value::Void);
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compress", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compress", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1a = l2a.clone();
s2i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "put", "(Ljava/lang/Object;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "getStringValue", "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "result", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s2i = l3i;
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/KeyCompressor", name: "lambda$new$0", descriptor: "(ILjava/lang/String;)V" }, vec![Value::R(s1a.clone()), Value::I(s2i)]);
rt.invoke(Call::Virtual, "java/util/Optional", "ifPresent", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "decompress", "Lit/unimi/dsi/fastutil/ints/Int2ObjectMap;", &s0a)?.r();
s1i = l3i;
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/Int2ObjectMap", "put", "(ILjava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/KeyCompressor", "compressString", "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", &s0a)?.r();
s1a = l2a.clone();
s2i = l1i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "put", "(Ljava/lang/Object;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/KeyCompressor",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/util/stream/Stream;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;Ljava/util/stream/Stream<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "decompress", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "compress", descriptor: "(Ljava/lang/String;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compress", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$1", descriptor: "(Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(ILjava/lang/String;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "decompress", descriptor: "Lit/unimi/dsi/fastutil/ints/Int2ObjectMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lit/unimi/dsi/fastutil/ints/Int2ObjectMap<TT;>;"), annotations: &[] } }, FieldInfo { name: "compress", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lit/unimi/dsi/fastutil/objects/Object2IntMap<TT;>;"), annotations: &[] } }, FieldInfo { name: "compressString", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lit/unimi/dsi/fastutil/objects/Object2IntMap<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "ops", descriptor: "Lcom/mojang/serialization/DynamicOps;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
