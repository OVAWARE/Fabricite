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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "elementTypeAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "constructor", &s0a, Value::R(s1a.clone()))?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NULL", "Lcom/google/gson/stream/JsonToken;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextNull", "()V", &[Value::R(s0a.clone())])?;
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "constructor", "Lcom/google/gson/internal/ObjectConstructor;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l2a = s0a.take();
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginArray", "()V", &[Value::R(s0a.clone())])?;
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "elementTypeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 33; continue 'run;
}
60 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endArray", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::Void);
}
10 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginArray", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "elementTypeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 22; continue 'run;
}
52 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endArray", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::Void);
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Collection;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = rt.check_cast(s2a.take(), "java/util/Collection")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Collection;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/CollectionTypeAdapterFactory$Adapter",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/TypeAdapter;Lcom/google/gson/internal/ObjectConstructor;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/TypeAdapter<TE;>;Lcom/google/gson/internal/ObjectConstructor<+Ljava/util/Collection<TE;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/util/Collection;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonReader;)Ljava/util/Collection<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/util/Collection;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonWriter;Ljava/util/Collection<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "elementTypeAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/TypeAdapter<TE;>;"), annotations: &[] } }, FieldInfo { name: "constructor", descriptor: "Lcom/google/gson/internal/ObjectConstructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/internal/ObjectConstructor<+Ljava/util/Collection<TE;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/gson/TypeAdapter<Ljava/util/Collection<TE;>;>;"), annotations: &[] },
    record: &[],
};
