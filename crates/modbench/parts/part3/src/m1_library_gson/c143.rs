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
rt.enter(crate::m1_library_gson::c48::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "fieldsData", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "beginObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "fieldsData", "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "serializedFields", "Ljava/util/List;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 28; continue 'run;
}
28 => {
s0a = l3a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 58; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4a = s0a.take();
s0a = l4a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 28; continue 'run;
}
58 => {
pc = 67; continue 'run;
}
61 => {
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m14, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
67 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "endObject", "()Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 61; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "createAccumulator", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "fieldsData", "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;", &s0a)?.r();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData", "deserializedFields", "Ljava/util/Map;", &s0a)?.r();
l3a = s0a.take();
s0a = l1a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "beginObject", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 33; continue 'run;
}
33 => {
s0a = l1a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "nextName", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 71; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l1a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "skipValue", "()V", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 79; continue 'run;
}
71 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
s3a = l5a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "readField", "(Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 79; continue 'run;
}
79 => {
pc = 33; continue 'run;
}
82 => {
pc = 105; continue 'run;
}
85 => {
l4a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m1_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
97 => {
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m14, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
105 => {
s0a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "endObject", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter", "finalize", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalStateException") { s0a = Some(thrown.0); pc = 85; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 97; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$Adapter",
    super_name: "com/google/gson/TypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonWriter;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAccumulator", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "readField", descriptor: "(Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TA;Lcom/google/gson/stream/JsonReader;Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "finalize", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TA;)TT;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "fieldsData", descriptor: "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory$FieldsData;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;A:Ljava/lang/Object;>Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] },
    record: &[],
};
