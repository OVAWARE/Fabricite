#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("com/google/gson/internal/bind/TypeAdapters$12", "val$longAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m1_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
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
let mut l3i: i32 = 0i32;
let mut l3j: i64 = 0i64;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginArray", "()V", &[Value::R(s0a.clone())])?;
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapters$12", "val$longAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l3j = s0j;
s0a = l2a.clone();
s1j = l3j;
s1a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s1j)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 12; continue 'run;
}
48 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endArray", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0a = rt.new_object("java/util/concurrent/atomic/AtomicLongArray")?;
s1a = s0a.clone(); 
s2i = l3i;
rt.invoke(Call::Special, "java/util/concurrent/atomic/AtomicLongArray", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 72; continue 'run;
}
72 => {
s0i = l5i;
s1i = l3i;
if s0i >= s1i { pc = 105; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l4a.clone();
s1i = l5i;
s2a = l2a.clone();
s3i = l5i;
s2a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/Long")?;
s2j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s2a.clone())])?.j();
rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicLongArray", "set", "(IJ)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::J(s2j)])?;
l5i = l5i.wrapping_add(1i32);
pc = 72; continue 'run;
}
105 => {
s0a = l4a.clone();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginArray", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0i = 0i32;
l3i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicLongArray", "length", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 41; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/TypeAdapters$12", "val$longAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = l3i;
s2j = rt.invoke(Call::Virtual, "java/util/concurrent/atomic/AtomicLongArray", "get", "(I)J", &[Value::R(s2a.clone()), Value::I(s3i)])?.j();
s2a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s2j)])?.r();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 13; continue 'run;
}
41 => {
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$12", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/util/concurrent/atomic/AtomicLongArray;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s2a = rt.check_cast(s2a.take(), "java/util/concurrent/atomic/AtomicLongArray")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$12", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/util/concurrent/atomic/AtomicLongArray;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TypeAdapters$12",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/TypeAdapter;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/util/concurrent/atomic/AtomicLongArray;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/util/concurrent/atomic/AtomicLongArray;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$longAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicLongArray;>;"), annotations: &[] },
    record: &[],
};
