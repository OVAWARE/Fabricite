#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s4a = l2a.clone();
s5a = l3a.clone();
rt.enter(crate::m5_library_gson::c154::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.put_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentTypeAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentType", &s0a, Value::R(s1a.clone()))?;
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
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginArray", "()V", &[Value::R(s0a.clone())])?;
pc = 28; continue 'run;
}
28 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentTypeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 28; continue 'run;
}
53 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endArray", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentType", "Ljava/lang/Class;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentType", "Ljava/lang/Class;", &s0a)?.r();
s1i = l3i;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 85; continue 'run;
}
85 => {
s0i = l5i;
s1i = l3i;
if s0i >= s1i { pc = 110; continue 'run; }
pc = 91; continue 'run;
}
91 => {
s0a = l4a.clone();
s1i = l5i;
s2a = l2a.clone();
s3i = l5i;
s2a = rt.invoke(Call::Virtual, "java/util/ArrayList", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
rt.invoke(Call::Static, "java/lang/reflect/Array", "set", "(Ljava/lang/Object;ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
l5i = l5i.wrapping_add(1i32);
pc = 85; continue 'run;
}
110 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
113 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentType", "Ljava/lang/Class;", &s0a)?.r();
s1i = l3i;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Array", "getLength", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l2a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "get", "(Ljava/lang/Object;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ArrayTypeAdapter", "componentTypeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l5a.clone();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 23; continue 'run;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/ArrayTypeAdapter$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c97::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/ArrayTypeAdapter", "FACTORY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ArrayTypeAdapter",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/TypeAdapter;Ljava/lang/Class;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/Gson;Lcom/google/gson/TypeAdapter<TE;>;Ljava/lang/Class<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "componentType", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<TE;>;"), annotations: &[] } }, FieldInfo { name: "componentTypeAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/gson/TypeAdapter<TE;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<E:Ljava/lang/Object;>Lcom/google/gson/TypeAdapter<Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
