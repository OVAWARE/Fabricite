#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/internal/Excluder", "DEFAULT", "Lcom/google/gson/internal/Excluder;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "excluder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/LongSerializationPolicy", "DEFAULT", "Lcom/google/gson/LongSerializationPolicy;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "longSerializationPolicy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_FIELD_NAMING_STRATEGY", "Lcom/google/gson/FieldNamingStrategy;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "fieldNamingPolicy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/GsonBuilder", "instanceCreators", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/GsonBuilder", "factories", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/GsonBuilder", "hierarchyFactories", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/GsonBuilder", "serializeNulls", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_DATE_PATTERN", "Ljava/lang/String;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "datePattern", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 2i32;
rt.put_field("com/google/gson/GsonBuilder", "dateStyle", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 2i32;
rt.put_field("com/google/gson/GsonBuilder", "timeStyle", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/GsonBuilder", "complexMapKeySerialization", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/GsonBuilder", "serializeSpecialFloatingPointValues", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/GsonBuilder", "escapeHtmlChars", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_FORMATTING_STYLE", "Lcom/google/gson/FormattingStyle;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "formattingStyle", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/GsonBuilder", "generateNonExecutableJson", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_STRICTNESS", "Lcom/google/gson/Strictness;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "strictness", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/GsonBuilder", "useJdkUnsafe", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_OBJECT_TO_NUMBER_STRATEGY", "Lcom/google/gson/ToNumberStrategy;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "objectToNumberStrategy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_NUMBER_TO_NUMBER_STRATEGY", "Lcom/google/gson/ToNumberStrategy;")?.r();
rt.put_field("com/google/gson/GsonBuilder", "numberToNumberStrategy", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayDeque")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayDeque", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/gson/GsonBuilder", "reflectionFilters", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/FormattingStyle", "PRETTY", "Lcom/google/gson/FormattingStyle;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "setFormattingStyle", "(Lcom/google/gson/FormattingStyle;)Lcom/google/gson/GsonBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/FormattingStyle")?;
rt.put_field("com/google/gson/GsonBuilder", "formattingStyle", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/Gson")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c13::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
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
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "JSON_ELEMENT_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "objectToNumberStrategy", "Lcom/google/gson/ToNumberStrategy;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/bind/ObjectTypeAdapter").and_then(|()| rt.enter(crate::m5_library_gson::c140::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "excluder", "Lcom/google/gson/internal/Excluder;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m5_library_gson::c14::m38, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m5_library_gson::c14::m39, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "INTEGER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BYTE_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "SHORT_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/GsonBuilder", "longSerializationPolicy", "Lcom/google/gson/LongSerializationPolicy;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/LongSerializationPolicy", "typeAdapter", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = rt.get_static("java/lang/Long", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Long"));
s3a = l4a.clone();
s1a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("java/lang/Double", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Double"));
s3a = l0a.clone();
s3a = rt.enter(crate::m5_library_gson::c14::m36, &[Value::R(s3a.clone())])?.r();
s1a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("java/lang/Float", "TYPE", "Ljava/lang/Class;")?.r();
s2a = Some(Obj::class("java/lang/Float"));
s3a = l0a.clone();
s3a = rt.enter(crate::m5_library_gson::c14::m37, &[Value::R(s3a.clone())])?.r();
s1a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "numberToNumberStrategy", "Lcom/google/gson/ToNumberStrategy;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/bind/NumberTypeAdapter").and_then(|()| rt.enter(crate::m5_library_gson::c137::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_BOOLEAN_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = Some(Obj::class("java/util/concurrent/atomic/AtomicLong"));
s2a = l4a.clone();
s2a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m1, &[Value::R(s2a.clone())]))?.r();
s1a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = Some(Obj::class("java/util/concurrent/atomic/AtomicLongArray"));
s2a = l4a.clone();
s2a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m2, &[Value::R(s2a.clone())]))?.r();
s1a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_ARRAY_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CHARACTER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUILDER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUFFER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIG_DECIMAL_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIG_INTEGER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "LAZILY_PARSED_NUMBER_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "URL_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "URI_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "UUID_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CURRENCY_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "LOCALE_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "INET_ADDRESS_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIT_SET_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/DefaultDateTypeAdapter", "DEFAULT_STYLE_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CALENDAR_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m5, &[]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 352; continue 'run; }
pc = 345; continue 'run;
}
345 => {
s0a = l3a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 352; continue 'run;
}
352 => {
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "SQL_TYPE_FACTORIES", "Ljava/util/List;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/ArrayTypeAdapter", "FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CLASS_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/CollectionTypeAdapterFactory")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
rt.enter(crate::m5_library_gson::c100::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/MapTypeAdapterFactory")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/GsonBuilder", "complexMapKeySerialization", "Z", &s4a)?.i();
rt.enter(crate::m5_library_gson::c134::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ENUM_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory")?;
s2a = s1a.clone(); 
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.get_field("com/google/gson/GsonBuilder", "fieldNamingPolicy", "Lcom/google/gson/FieldNamingStrategy;", &s4a)?.r();
s5a = l0a.clone();
s5a = rt.get_field("com/google/gson/GsonBuilder", "excluder", "Lcom/google/gson/internal/Excluder;", &s5a)?.r();
s6a = l2a.clone();
s7a = l0a.clone();
s7a = rt.get_field("com/google/gson/GsonBuilder", "reflectionFilters", "Ljava/util/ArrayDeque;", &s7a)?.r();
s7a = rt.init("com/google/gson/GsonBuilder").and_then(|()| rt.enter(crate::m5_library_gson::c14::m35, &[Value::R(s7a.clone())]))?.r();
rt.enter(crate::m5_library_gson::c148::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l3a.clone();
rt.invoke(Call::Virtual, "java/util/ArrayList", "trimToSize", "()V", &[Value::R(s0a.clone())])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 58; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i == 0 { pc = 43; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 54; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 54; continue 'run;
}
54 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "singletonList", "(Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
58 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/GsonBuilder", "serializeSpecialFloatingPointValues", "Z", &s0a)?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "DOUBLE", "Lcom/google/gson/TypeAdapter;")?.r();
pc = 16; continue 'run;
}
13 => {
s0a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "DOUBLE_STRICT", "Lcom/google/gson/TypeAdapter;")?.r();
pc = 16; continue 'run;
}
16 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/GsonBuilder", "serializeSpecialFloatingPointValues", "Z", &s0a)?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "FLOAT", "Lcom/google/gson/TypeAdapter;")?.r();
pc = 16; continue 'run;
}
13 => {
s0a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "FLOAT_STRICT", "Lcom/google/gson/TypeAdapter;")?.r();
pc = 16; continue 'run;
}
16 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/GsonBuilder", "factories", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 36; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/GsonBuilder", "factories", "Ljava/util/List;", &s2a)?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Static, "java/util/Collections", "reverse", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/GsonBuilder", "hierarchyFactories", "Ljava/util/List;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 72; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/GsonBuilder", "hierarchyFactories", "Ljava/util/List;", &s2a)?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Static, "java/util/Collections", "reverse", "(Ljava/util/List;)V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 72; continue 'run;
}
72 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "SUPPORTS_SQL_TYPES", "Z")?.i();
l3i = s0i;
s0a = None;
l4a = s0a.take();
s0a = None;
l5a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 72; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 72; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.get_static("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "DATE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(Ljava/lang/String;)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 143; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_DATE_TYPE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(Ljava/lang/String;)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_DATE_TYPE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/GsonBuilder", "datePattern", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(Ljava/lang/String;)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
pc = 143; continue 'run;
}
72 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/GsonBuilder", "dateStyle", "I", &s0a)?.i();
s1i = 2i32;
if s0i != s1i { pc = 88; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/GsonBuilder", "timeStyle", "I", &s0a)?.i();
s1i = 2i32;
if s0i == s1i { pc = 142; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = rt.get_static("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "DATE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "dateStyle", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/GsonBuilder", "timeStyle", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(II)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l2a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 143; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_DATE_TYPE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "dateStyle", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/GsonBuilder", "timeStyle", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(II)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l4a = s0a.take();
s0a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_DATE_TYPE", "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;")?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/GsonBuilder", "dateStyle", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/GsonBuilder", "timeStyle", "I", &s2a)?.i();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "createAdapterFactory", "(II)Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l5a = s0a.take();
pc = 143; continue 'run;
}
142 => {
return Ok(Value::Void);
}
143 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0i = l3i;
if s0i == 0 { pc = 173; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l1a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l1a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 173; continue 'run;
}
173 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_STRICTNESS", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/FormattingStyle", "COMPACT", "Lcom/google/gson/FormattingStyle;")?.r();
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_FORMATTING_STYLE", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_DATE_PATTERN", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/FieldNamingPolicy", "IDENTITY", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_FIELD_NAMING_STRATEGY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/ToNumberPolicy", "DOUBLE", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_OBJECT_TO_NUMBER_STRATEGY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/ToNumberPolicy", "LAZILY_PARSED_NUMBER", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_NUMBER_TO_NUMBER_STRATEGY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor")?;
s1a = s0a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
s3i = 1i32;
s4a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.enter(crate::m5_library_gson::c58::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_CONSTRUCTOR_CONSTRUCTOR", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_CONSTRUCTOR_CONSTRUCTOR", "Lcom/google/gson/internal/ConstructorConstructor;")?.r();
rt.enter(crate::m5_library_gson::c125::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_JSON_ADAPTER_ANNOTATION_TYPE_ADAPTER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/GsonBuilder")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c14::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT", "Lcom/google/gson/GsonBuilder;")?.r();
s1a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_CONSTRUCTOR_CONSTRUCTOR", "Lcom/google/gson/internal/ConstructorConstructor;")?.r();
s2a = rt.get_static("com/google/gson/GsonBuilder", "DEFAULT_JSON_ADAPTER_ANNOTATION_TYPE_ADAPTER_FACTORY", "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;")?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/GsonBuilder", "createFactories", "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_static("com/google/gson/GsonBuilder", "DEFAULT_TYPE_ADAPTER_FACTORIES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/GsonBuilder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/Gson;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setVersion", descriptor: "(D)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "excludeFieldsWithModifiers", descriptor: "([I)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "generateNonExecutableJson", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "excludeFieldsWithoutExposeAnnotation", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializeNulls", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "enableComplexMapKeySerialization", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "disableInnerClassSerialization", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLongSerializationPolicy", descriptor: "(Lcom/google/gson/LongSerializationPolicy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFieldNamingPolicy", descriptor: "(Lcom/google/gson/FieldNamingPolicy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFieldNamingStrategy", descriptor: "(Lcom/google/gson/FieldNamingStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setObjectToNumberStrategy", descriptor: "(Lcom/google/gson/ToNumberStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setNumberToNumberStrategy", descriptor: "(Lcom/google/gson/ToNumberStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setExclusionStrategies", descriptor: "([Lcom/google/gson/ExclusionStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addSerializationExclusionStrategy", descriptor: "(Lcom/google/gson/ExclusionStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addDeserializationExclusionStrategy", descriptor: "(Lcom/google/gson/ExclusionStrategy;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setPrettyPrinting", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setFormattingStyle", descriptor: "(Lcom/google/gson/FormattingStyle;)Lcom/google/gson/GsonBuilder;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLenient", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "setStrictness", descriptor: "(Lcom/google/gson/Strictness;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "disableHtmlEscaping", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setDateFormat", descriptor: "(Ljava/lang/String;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setDateFormat", descriptor: "(I)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "setDateFormat", descriptor: "(II)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkDateFormatStyle", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "registerTypeAdapter", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNonOverridableAdapter", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "registerTypeAdapterFactory", descriptor: "(Lcom/google/gson/TypeAdapterFactory;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "registerTypeHierarchyAdapter", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/Object;)Lcom/google/gson/GsonBuilder;"), annotations: &[] }, default: None },
        MethodInfo { name: "serializeSpecialFloatingPointValues", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "disableJdkUnsafe", descriptor: "()Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addReflectionAccessFilter", descriptor: "(Lcom/google/gson/ReflectionAccessFilter;)Lcom/google/gson/GsonBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "()Lcom/google/gson/Gson;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFactories", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;)Ljava/util/List;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/internal/ConstructorConstructor;Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;)Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newImmutableList", descriptor: "(Ljava/util/Collection;)Ljava/util/List;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<TE;>;)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "doubleAdapter", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floatAdapter", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addUserDefinedAdapters", descriptor: "(Ljava/util/List;)V", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addDateTypeAdapters", descriptor: "(Ljava/util/List;)V", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULT_JSON_NON_EXECUTABLE", descriptor: "Z", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_STRICTNESS", descriptor: "Lcom/google/gson/Strictness;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_FORMATTING_STYLE", descriptor: "Lcom/google/gson/FormattingStyle;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_ESCAPE_HTML", descriptor: "Z", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_SERIALIZE_NULLS", descriptor: "Z", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_COMPLEX_MAP_KEYS", descriptor: "Z", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_SPECIALIZE_FLOAT_VALUES", descriptor: "Z", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_USE_JDK_UNSAFE", descriptor: "Z", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_DATE_PATTERN", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_FIELD_NAMING_STRATEGY", descriptor: "Lcom/google/gson/FieldNamingStrategy;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_OBJECT_TO_NUMBER_STRATEGY", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_NUMBER_TO_NUMBER_STRATEGY", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_CONSTRUCTOR_CONSTRUCTOR", descriptor: "Lcom/google/gson/internal/ConstructorConstructor;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_JSON_ADAPTER_ANNOTATION_TYPE_ADAPTER_FACTORY", descriptor: "Lcom/google/gson/internal/bind/JsonAdapterAnnotationTypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT", descriptor: "Lcom/google/gson/GsonBuilder;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_TYPE_ADAPTER_FACTORIES", descriptor: "Ljava/util/List;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "excluder", descriptor: "Lcom/google/gson/internal/Excluder;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "longSerializationPolicy", descriptor: "Lcom/google/gson/LongSerializationPolicy;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "fieldNamingPolicy", descriptor: "Lcom/google/gson/FieldNamingStrategy;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "instanceCreators", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Lcom/google/gson/InstanceCreator<*>;>;"), annotations: &[] } }, FieldInfo { name: "factories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "hierarchyFactories", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }, FieldInfo { name: "serializeNulls", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "datePattern", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "dateStyle", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "timeStyle", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "complexMapKeySerialization", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "serializeSpecialFloatingPointValues", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "escapeHtmlChars", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "formattingStyle", descriptor: "Lcom/google/gson/FormattingStyle;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "generateNonExecutableJson", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "strictness", descriptor: "Lcom/google/gson/Strictness;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "useJdkUnsafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "objectToNumberStrategy", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "numberToNumberStrategy", descriptor: "Lcom/google/gson/ToNumberStrategy;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "reflectionFilters", descriptor: "Ljava/util/ArrayDeque;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/ArrayDeque<Lcom/google/gson/ReflectionAccessFilter;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
