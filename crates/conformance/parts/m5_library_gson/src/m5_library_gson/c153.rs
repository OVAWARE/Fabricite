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
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6i = args.get(6).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c149::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/TreeTypeAdapter$GsonContextImpl")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = None;
rt.enter(crate::m5_library_gson::c151::m4, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "context", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "serializer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "deserializer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "gson", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "typeToken", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "skipPastForGetDelegateAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l6i;
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "nullSafe", &s0a, Value::I(s1i))?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "deserializer", "Lcom/google/gson/JsonDeserializer;", &s0a)?.r();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c153::m4, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/Streams").and_then(|()| rt.enter(crate::m5_library_gson::c90::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "nullSafe", "Z", &s0a)?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "isJsonNull", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "deserializer", "Lcom/google/gson/JsonDeserializer;", &s0a)?.r();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "typeToken", "Lcom/google/gson/reflect/TypeToken;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "context", "Lcom/google/gson/internal/bind/TreeTypeAdapter$GsonContextImpl;", &s3a)?.r();
s0a = rt.invoke(Call::Interface, "com/google/gson/JsonDeserializer", "deserialize", "(Lcom/google/gson/JsonElement;Ljava/lang/reflect/Type;Lcom/google/gson/JsonDeserializationContext;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "serializer", "Lcom/google/gson/JsonSerializer;", &s0a)?.r();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c153::m4, &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s2a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
17 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "nullSafe", "Z", &s0a)?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 34; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "nullValue", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::Void);
}
34 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "serializer", "Lcom/google/gson/JsonSerializer;", &s0a)?.r();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "typeToken", "Lcom/google/gson/reflect/TypeToken;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "context", "Lcom/google/gson/internal/bind/TreeTypeAdapter$GsonContextImpl;", &s3a)?.r();
s0a = rt.invoke(Call::Interface, "com/google/gson/JsonSerializer", "serialize", "(Ljava/lang/Object;Ljava/lang/reflect/Type;Lcom/google/gson/JsonSerializationContext;)Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
rt.init("com/google/gson/internal/Streams").and_then(|()| rt.enter(crate::m5_library_gson::c90::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
return Ok(Value::Void);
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "delegate", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "gson", "Lcom/google/gson/Gson;", &s1a)?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "skipPastForGetDelegateAdapter", "Lcom/google/gson/TypeAdapterFactory;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "typeToken", "Lcom/google/gson/reflect/TypeToken;", &s3a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getDelegateAdapter", "(Lcom/google/gson/TypeAdapterFactory;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/gson/internal/bind/TreeTypeAdapter", "delegate", &s1a, Value::R(s2a.clone()))?;
l1a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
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
s0a = rt.get_field("com/google/gson/internal/bind/TreeTypeAdapter", "serializer", "Lcom/google/gson/JsonSerializer;", &s0a)?.r();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
pc = 15; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c153::m4, &[Value::R(s0a.clone())])?.r();
pc = 15; continue 'run;
}
15 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TreeTypeAdapter",
    super_name: "com/google/gson/internal/bind/SerializationDelegatingTypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/JsonSerializer;Lcom/google/gson/JsonDeserializer;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/TypeAdapterFactory;Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/JsonSerializer<TT;>;Lcom/google/gson/JsonDeserializer<TT;>;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;Lcom/google/gson/TypeAdapterFactory;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/JsonSerializer;Lcom/google/gson/JsonDeserializer;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/TypeAdapterFactory;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/JsonSerializer<TT;>;Lcom/google/gson/JsonDeserializer<TT;>;Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;Lcom/google/gson/TypeAdapterFactory;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonWriter;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "delegate", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSerializationDelegate", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newFactory", descriptor: "(Lcom/google/gson/reflect/TypeToken;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/gson/reflect/TypeToken<*>;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newFactoryWithMatchRawType", descriptor: "(Lcom/google/gson/reflect/TypeToken;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/gson/reflect/TypeToken<*>;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newTypeHierarchyFactory", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/Object;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serializer", descriptor: "Lcom/google/gson/JsonSerializer;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/JsonSerializer<TT;>;"), annotations: &[] } }, FieldInfo { name: "deserializer", descriptor: "Lcom/google/gson/JsonDeserializer;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/JsonDeserializer<TT;>;"), annotations: &[] } }, FieldInfo { name: "gson", descriptor: "Lcom/google/gson/Gson;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "typeToken", descriptor: "Lcom/google/gson/reflect/TypeToken;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/reflect/TypeToken<TT;>;"), annotations: &[] } }, FieldInfo { name: "skipPastForGetDelegateAdapter", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "context", descriptor: "Lcom/google/gson/internal/bind/TreeTypeAdapter$GsonContextImpl;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/internal/bind/TreeTypeAdapter<TT;>.GsonContextImpl;"), annotations: &[] } }, FieldInfo { name: "nullSafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "delegate", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x42, signature: Some("Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<T:Ljava/lang/Object;>Lcom/google/gson/internal/bind/SerializationDelegatingTypeAdapter<TT;>;"), annotations: &[] },
    record: &[],
};
