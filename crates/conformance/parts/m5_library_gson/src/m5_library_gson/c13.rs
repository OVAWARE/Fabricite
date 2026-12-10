#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/lang/ThreadLocal")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/ThreadLocal", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/Gson", "threadLocalAdapterResults", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/concurrent/ConcurrentHashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/concurrent/ConcurrentHashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/Gson", "typeTokenCache", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "excluder", "Lcom/google/gson/internal/Excluder;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "excluder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "fieldNamingPolicy", "Lcom/google/gson/FieldNamingStrategy;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "fieldNamingStrategy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s3a = rt.get_field("com/google/gson/GsonBuilder", "instanceCreators", "Ljava/util/Map;", &s3a)?.r();
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/google/gson/Gson", "instanceCreators", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "serializeNulls", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "serializeNulls", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "complexMapKeySerialization", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "complexMapKeySerialization", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "generateNonExecutableJson", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "generateNonExecutableJson", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "escapeHtmlChars", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "htmlSafe", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "formattingStyle", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "strictness", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "serializeSpecialFloatingPointValues", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "serializeSpecialFloatingPointValues", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "useJdkUnsafe", "Z", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "useJdkUnsafe", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "longSerializationPolicy", "Lcom/google/gson/LongSerializationPolicy;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "longSerializationPolicy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "datePattern", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "dateStyle", "I", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "dateStyle", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "timeStyle", "I", &s1a)?.i();
rt.put_field("com/google/gson/Gson", "timeStyle", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "factories", "Ljava/util/List;", &s1a)?.r();
s1a = rt.init("com/google/gson/GsonBuilder").and_then(|()| rt.enter(crate::m5_library_gson::c14::m35, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/Gson", "builderFactories", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "hierarchyFactories", "Ljava/util/List;", &s1a)?.r();
s1a = rt.init("com/google/gson/GsonBuilder").and_then(|()| rt.enter(crate::m5_library_gson::c14::m35, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/Gson", "builderHierarchyFactories", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "objectToNumberStrategy", "Lcom/google/gson/ToNumberStrategy;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "objectToNumberStrategy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "numberToNumberStrategy", "Lcom/google/gson/ToNumberStrategy;", &s1a)?.r();
rt.put_field("com/google/gson/Gson", "numberToNumberStrategy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "reflectionFilters", "Ljava/util/ArrayDeque;", &s1a)?.r();
s1a = rt.init("com/google/gson/GsonBuilder").and_then(|()| rt.enter(crate::m5_library_gson::c14::m35, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/Gson", "reflectionFilters", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT", "Lcom/google/gson/GsonBuilder;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 233; continue 'run; }
pc = 209; continue 'run;
}
209 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_CONSTRUCTOR_CONSTRUCTOR", "Lcom/google/gson/internal/ConstructorConstructor;")?.r();
rt.put_field("com/google/gson/Gson", "constructorConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_JSON_ADAPTER_ANNOTATION_TYPE_ADAPTER_FACTORY", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;")?.r();
rt.put_field("com/google/gson/Gson", "jsonAdapterFactory", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_TYPE_ADAPTER_FACTORIES", "Ljava/util/List;")?.r();
rt.put_field("com/google/gson/Gson", "factories", &s0a, Value::R(s1a.clone()))?;
pc = 287; continue 'run;
}
233 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/ConstructorConstructor")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/Gson", "instanceCreators", "Ljava/util/Map;", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/Gson", "useJdkUnsafe", "Z", &s4a)?.i();
s5a = l0a.clone();
s5a = rt.get_field("com/google/gson/Gson", "reflectionFilters", "Ljava/util/List;", &s5a)?.r();
rt.enter(crate::m5_library_gson::c58::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone())])?;
rt.put_field("com/google/gson/Gson", "constructorConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/Gson", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s3a)?.r();
rt.enter(crate::m5_library_gson::c125::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/google/gson/Gson", "jsonAdapterFactory", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/Gson", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/Gson", "jsonAdapterFactory", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", &s3a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "createFactories", "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;)Ljava/util/List;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/google/gson/Gson", "factories", &s0a, Value::R(s1a.clone()))?;
pc = 287; continue 'run;
}
287 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
s1a = Some(rt.intern("type must not be null"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "typeTokenCache", "Ljava/util/concurrent/ConcurrentMap;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/concurrent/ConcurrentMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapter")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 29; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l2a.clone();
l3a = s0a.take();
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "threadLocalAdapterResults", "Ljava/lang/ThreadLocal;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l3a.clone();
if s0a.is_some() { pc = 69; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "threadLocalAdapterResults", "Ljava/lang/ThreadLocal;", &s0a)?.r();
s1a = l3a.clone();
rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "set", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
l4i = s0i;
pc = 89; continue 'run;
}
69 => {
s0a = l3a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapter")?;
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 89; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
89 => {
s0a = None;
l5a = s0a.take();
s0a = match rt.new_object("com/google/gson/Gson$FutureTypeAdapter") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.enter(crate::m5_library_gson::c12::m0, &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l6a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/Gson", "factories", "Ljava/util/List;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l7a = s0a.take();
pc = 122; continue 'run;
}
122 => {
s0a = l7a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 183; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = l7a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l8a = s0a.take();
s0a = l8a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "com/google/gson/TypeAdapterFactory", "create", "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 180; continue 'run; }
pc = 160; continue 'run;
}
160 => {
s0a = l6a.clone();
s1a = l5a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/Gson$FutureTypeAdapter", "setDelegate", "(Lcom/google/gson/TypeAdapter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 183; continue 'run;
}
180 => {
pc = 122; continue 'run;
}
183 => {
s0i = l4i;
if s0i == 0 { pc = 215; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "threadLocalAdapterResults", "Ljava/lang/ThreadLocal;", &s0a)?.r();
rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 215; continue 'run;
}
198 => {
l9a = s0a.take();
s0i = l4i;
if s0i == 0 { pc = 212; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "threadLocalAdapterResults", "Ljava/lang/ThreadLocal;", &s0a)?.r();
rt.invoke(Call::Virtual, "java/lang/ThreadLocal", "remove", "()V", &[Value::R(s0a.clone())])?;
pc = 212; continue 'run;
}
212 => {
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
215 => {
s0a = l5a.clone();
if s0a.is_some() { pc = 247; continue 'run; }
pc = 220; continue 'run;
}
220 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("GSON (2.14.0) cannot handle "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
247 => {
s0i = l4i;
if s0i == 0 { pc = 262; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "typeTokenCache", "Ljava/util/concurrent/ConcurrentMap;", &s0a)?.r();
s1a = l3a.clone();
rt.invoke(Call::Interface, "java/util/concurrent/ConcurrentMap", "putAll", "(Ljava/util/Map;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 262; continue 'run;
}
262 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 198; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m19, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
s0a = l1a.clone();
s1a = Some(rt.intern("skipPast must not be null"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s1a = Some(rt.intern("type must not be null"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "jsonAdapterFactory", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", &s0a)?.r();
s1a = l2a.clone();
s2a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory", "isClassJsonAdapterFactory", "(Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/TypeAdapterFactory;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "jsonAdapterFactory", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", &s0a)?.r();
l1a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "factories", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 45; continue 'run;
}
45 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/TypeAdapterFactory")?;
l5a = s0a.take();
s0i = l3i;
if s0i != 0 { pc = 82; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l5a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 45; continue 'run; }
pc = 77; continue 'run;
}
77 => {
s0i = 1i32;
l3i = s0i;
pc = 45; continue 'run;
}
82 => {
s0a = l5a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/TypeAdapterFactory", "create", "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 101; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
101 => {
pc = 45; continue 'run;
}
104 => {
s0i = l3i;
if s0i == 0 { pc = 136; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("GSON cannot serialize or deserialize "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
136 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 12; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/JsonNull", "INSTANCE", "Lcom/google/gson/JsonNull;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Lcom/google/gson/JsonElement;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;Ljava/lang/reflect/Type;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;Ljava/lang/reflect/Type;Ljava/lang/Appendable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s1a = l3a.clone();
s1a = match rt.init("com/google/gson/internal/Streams").and_then(|()| rt.enter(crate::m5_library_gson::c90::m3, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/Gson", "newJsonWriter", "(Ljava/io/Writer;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l4a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Ljava/lang/Object;Ljava/lang/reflect/Type;Lcom/google/gson/stream/JsonWriter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 33; continue 'run;
}
21 => {
l4a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
33 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 21; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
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
s1a = l2a.clone();
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m18, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
if s0a.is_none() { pc = 34; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 51; continue 'run;
}
34 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 51; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 51; continue 'run;
}
51 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "isHtmlSafe", "()Z", &[Value::R(s0a.clone())])?.i();
l6i = s0i;
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getSerializeNulls", "()Z", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0a = l3a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "htmlSafe", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "serializeNulls", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l4a.clone();
s1a = l3a.clone();
s2a = l1a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l3a.clone();
s1a = l5a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1i = l6i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s1i = l7i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 178; continue 'run;
}
107 => {
l8a = s0a.take();
s0a = match rt.new_object("com/google/gson/JsonIOException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l8a.clone();
match rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
119 => {
l8a = s0a.take();
s0a = match rt.new_object("java/lang/AssertionError") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = Some(rt.intern("AssertionError (GSON 2.14.0): "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l8a.clone();
s3a = match rt.invoke(Call::Virtual, "java/lang/AssertionError", "getMessage", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l8a.clone();
match rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
155 => {
l9a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1i = l6i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s1i = l7i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l9a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
178 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 107; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/AssertionError") { s0a = Some(thrown.0); pc = 119; continue 'run; } s0a = Some(thrown.0); pc = 155; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 155; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Lcom/google/gson/JsonElement;Ljava/lang/Appendable;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s1a = l2a.clone();
s1a = match rt.init("com/google/gson/internal/Streams").and_then(|()| rt.enter(crate::m5_library_gson::c90::m3, &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/Gson", "newJsonWriter", "(Ljava/io/Writer;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/Gson", "toJson", "(Lcom/google/gson/JsonElement;Lcom/google/gson/stream/JsonWriter;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 28; continue 'run;
}
18 => {
l3a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
28 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 18; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "isHtmlSafe", "()Z", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getSerializeNulls", "()Z", &[Value::R(s0a.clone())])?.i();
l5i = s0i;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "htmlSafe", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "serializeNulls", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
if s0a.is_none() { pc = 51; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 68; continue 'run;
}
51 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 68; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = l2a.clone();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 68; continue 'run;
}
68 => {
s0a = l1a.clone();
s1a = l2a.clone();
match rt.init("com/google/gson/internal/Streams").and_then(|()| rt.enter(crate::m5_library_gson::c90::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l2a.clone();
s1a = l3a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1i = l4i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l5i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 163; continue 'run;
}
93 => {
l6a = s0a.take();
s0a = match rt.new_object("com/google/gson/JsonIOException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l6a.clone();
match rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
105 => {
l6a = s0a.take();
s0a = match rt.new_object("java/lang/AssertionError") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = Some(rt.intern("AssertionError (GSON 2.14.0): "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l6a.clone();
s3a = match rt.invoke(Call::Virtual, "java/lang/AssertionError", "getMessage", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l6a.clone();
match rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
141 => {
l7a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1i = l4i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1i = l5i;
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l7a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
163 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 93; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/AssertionError") { s0a = Some(thrown.0); pc = 105; continue 'run; } s0a = Some(thrown.0); pc = 141; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 141; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = rt.get_field("com/google/gson/Gson", "generateNonExecutableJson", "Z", &s0a)?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1a = Some(rt.intern(")]}'\n"));
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("com/google/gson/stream/JsonWriter")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m5_library_gson::c218::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "formattingStyle", "Lcom/google/gson/FormattingStyle;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setFormattingStyle", "(Lcom/google/gson/FormattingStyle;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "htmlSafe", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setHtmlSafe", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
if s1a.is_some() { pc = 53; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
pc = 57; continue 'run;
}
53 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
pc = 57; continue 'run;
}
57 => {
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "serializeNulls", "Z", &s1a)?.i();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "setSerializeNulls", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/stream/JsonReader")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m5_library_gson::c215::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
if s1a.is_some() { pc = 23; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
pc = 27; continue 'run;
}
23 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
pc = 27; continue 'run;
}
27 => {
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m19, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s2a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m18, &[Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/lang/String;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
6 => {
s0a = rt.new_object("java/io/StringReader")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/io/StringReader", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Ljava/io/Reader;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "newJsonReader", "(Ljava/io/Reader;)Lcom/google/gson/stream/JsonReader;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "fromJson", "(Lcom/google/gson/stream/JsonReader;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l3a.clone();
rt.init("com/google/gson/Gson").and_then(|()| rt.enter(crate::m5_library_gson::c13::m33, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
s0i = 1i32;
l3i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
if s0a.is_none() { pc = 26; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "strictness", "Lcom/google/gson/Strictness;", &s1a)?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 43; continue 'run;
}
26 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getStrictness", "()Lcom/google/gson/Strictness;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 43; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 43; continue 'run;
}
43 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s1a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l7a = s0a.take();
s0a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/google/gson/internal/Primitives").and_then(|()| rt.enter(crate::m5_library_gson::c81::m3, &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l8a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 152; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l8a.clone();
s1a = l7a.clone();
s0i = match rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 152; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = match rt.new_object("java/lang/ClassCastException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = Some(rt.intern("Type adapter '"));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l6a.clone();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = Some(rt.intern("' returned wrong type; requested "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l2a.clone();
s3a = match rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = Some(rt.intern(" but got instance of "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l7a.clone();
s3a = match rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = Some(rt.intern("\nVerify that the adapter was registered for the correct type."));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Special, "java/lang/ClassCastException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
152 => {
s0a = l7a.clone();
l9a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l9a.clone();
return Ok(Value::R(s0a.clone()));
}
165 => {
l5a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 183; continue 'run; }
pc = 171; continue 'run;
}
171 => {
s0a = None;
l6a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
183 => {
s0a = match rt.new_object("com/google/gson/JsonSyntaxException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l5a.clone();
match rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
193 => {
l5a = s0a.take();
s0a = match rt.new_object("com/google/gson/JsonSyntaxException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l5a.clone();
match rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
205 => {
l5a = s0a.take();
s0a = match rt.new_object("com/google/gson/JsonSyntaxException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l5a.clone();
match rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
217 => {
l5a = s0a.take();
s0a = match rt.new_object("java/lang/AssertionError") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = s2a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s3a = Some(rt.intern("AssertionError (GSON 2.14.0): "));
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l5a.clone();
s3a = match rt.invoke(Call::Virtual, "java/lang/AssertionError", "getMessage", "()Ljava/lang/String;", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l5a.clone();
match rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741825; continue 'run; }
}
253 => {
l10a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l10a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/EOFException") { s0a = Some(thrown.0); pc = 165; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalStateException") { s0a = Some(thrown.0); pc = 193; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 205; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/AssertionError") { s0a = Some(thrown.0); pc = 217; continue 'run; } s0a = Some(thrown.0); pc = 253; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 253; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 25; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("com/google/gson/stream/JsonToken", "END_DOCUMENT", "Lcom/google/gson/stream/JsonToken;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = match rt.new_object("com/google/gson/JsonSyntaxException") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = Some(rt.intern("JSON document was not fully consumed."));
match rt.enter(crate::m5_library_gson::c29::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
let thrown = rt.throw_ref(s0a.take()); { caught_exception = Some(thrown); pc = 1073741824; continue 'run; }
}
25 => {
pc = 48; continue 'run;
}
28 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
38 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
48 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "com/google/gson/stream/MalformedJsonException") { s0a = Some(thrown.0); pc = 28; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 38; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("{serializeNulls:"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/Gson", "serializeNulls", "Z", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(",factories:"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "factories", "Ljava/util/List;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(",instanceCreators:"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/Gson", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/Gson",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/GsonBuilder;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newBuilder", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "excluder", descriptor: "()Lcom/google/gson/internal/Excluder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fieldNamingStrategy", descriptor: "()Lcom/google/gson/FieldNamingStrategy;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializeNulls", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "htmlSafe", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAdapter", descriptor: "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getAdapter", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getDelegateAdapter", descriptor: "(Lcom/google/gson/TypeAdapterFactory;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/TypeAdapterFactory;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toJsonTree", descriptor: "(Ljava/lang/Object;)Lcom/google/gson/JsonElement;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJsonTree", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Type;)Lcom/google/gson/JsonElement;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Type;)Ljava/lang/String;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;Ljava/lang/Appendable;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Type;Ljava/lang/Appendable;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;Ljava/lang/reflect/Type;Lcom/google/gson/stream/JsonWriter;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Lcom/google/gson/JsonElement;)Ljava/lang/String;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Lcom/google/gson/JsonElement;Ljava/lang/Appendable;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/stream/JsonWriter;)V", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newJsonWriter", descriptor: "(Ljava/io/Writer;)Lcom/google/gson/stream/JsonWriter;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newJsonReader", descriptor: "(Ljava/io/Reader;)Lcom/google/gson/stream/JsonReader;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/lang/String;Ljava/lang/Class;)Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/String;Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/lang/String;Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/String;Ljava/lang/reflect/Type;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/lang/String;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/String;Lcom/google/gson/reflect/TypeToken<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/io/Reader;Ljava/lang/Class;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/io/Reader;Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/io/Reader;Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/io/Reader;Ljava/lang/reflect/Type;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/io/Reader;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/io/Reader;Lcom/google/gson/reflect/TypeToken<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Lcom/google/gson/stream/JsonReader;Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/stream/JsonReader;Ljava/lang/reflect/Type;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Lcom/google/gson/stream/JsonReader;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/stream/JsonReader;Lcom/google/gson/reflect/TypeToken<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Lcom/google/gson/JsonElement;Ljava/lang/Class;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/JsonElement;Ljava/lang/Class<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Lcom/google/gson/JsonElement;Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/JsonElement;Ljava/lang/reflect/Type;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/reflect/TypeToken;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/JsonElement;Lcom/google/gson/reflect/TypeToken<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "assertFullConsumption", descriptor: "(Ljava/lang/Object;Lcom/google/gson/stream/JsonReader;)V", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "JSON_NON_EXECUTABLE_PREFIX", descriptor: "Ljava/lang/String;", is_static: true, constant: Some(Constant::Str(")]}'\n")), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "threadLocalAdapterResults", descriptor: "Ljava/lang/ThreadLocal;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/ThreadLocal<Ljava/util/Map<Lcom/google/gson/reflect/TypeToken<*>;Lcom/google/gson/TypeAdapter<*>;>;>;"), annotations: &[] } }, FieldInfo { name: "typeTokenCache", descriptor: "Ljava/util/concurrent/ConcurrentMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/concurrent/ConcurrentMap<Lcom/google/gson/reflect/TypeToken<*>;Lcom/google/gson/TypeAdapter<*>;>;"), annotations: &[] } }, FieldInfo { name: "constructorConstructor", descriptor: "Lcom/google/gson/internal/ConstructorConstructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "jsonAdapterFactory", descriptor: "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "factories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "excluder", descriptor: "Lcom/google/gson/internal/Excluder;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "fieldNamingStrategy", descriptor: "Lcom/google/gson/FieldNamingStrategy;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "instanceCreators", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Lcom/google/gson/InstanceCreator<*>;>;"), annotations: &[] } }, FieldInfo { name: "serializeNulls", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "complexMapKeySerialization", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "generateNonExecutableJson", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "htmlSafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "formattingStyle", descriptor: "Lcom/google/gson/FormattingStyle;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "strictness", descriptor: "Lcom/google/gson/Strictness;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "serializeSpecialFloatingPointValues", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "useJdkUnsafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "datePattern", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "dateStyle", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "timeStyle", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "longSerializationPolicy", descriptor: "Lcom/google/gson/LongSerializationPolicy;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "builderFactories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "builderHierarchyFactories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "objectToNumberStrategy", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "numberToNumberStrategy", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "reflectionFilters", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
