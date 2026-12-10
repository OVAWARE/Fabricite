#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8i = args.get(8).map_or(0i32, |value| value.i());
    l9i = args.get(9).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$blockInaccessible", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$writeTypeAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$typeAdapter", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l8i;
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$isPrimitive", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l9i;
rt.put_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$isStaticFinalField", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
rt.enter(crate::m5_library_gson::c144::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$blockInaccessible", "Z", &s0a)?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", "Ljava/lang/reflect/Method;", &s0a)?.r();
if s0a.is_some() { pc = 25; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "field", "Ljava/lang/reflect/Field;", &s1a)?.r();
rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 33; continue 'run;
}
25 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", "Ljava/lang/reflect/Method;", &s1a)?.r();
rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 33; continue 'run;
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", "Ljava/lang/reflect/Method;", &s0a)?.r();
if s0a.is_none() { pc = 106; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", "Ljava/lang/reflect/Method;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s2i = 0i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
pc = 115; continue 'run;
}
56 => {
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$accessor", "Ljava/lang/reflect/Method;", &s0a)?.r();
s1i = 0i32;
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m5_library_gson::c201::m3, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l5a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Accessor "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" threw exception"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l4a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/reflect/InvocationTargetException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m5_library_gson::c20::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
106 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "field", "Ljava/lang/reflect/Field;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 115; continue 'run;
}
115 => {
s0a = l3a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 121; continue 'run; }
pc = 120; continue 'run;
}
120 => {
return Ok(Value::Void);
}
121 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "serializedName", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonWriter", "name", "(Ljava/lang/String;)Lcom/google/gson/stream/JsonWriter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$writeTypeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 56; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$typeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 64; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$isPrimitive", "Z", &s0a)?.i();
if s0i == 0 { pc = 64; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.new_object("com/google/gson/JsonParseException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("null is not allowed as value for record component '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "fieldName", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' of primitive type; at path "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getPath", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c23::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0a = l3a.clone();
s1i = l2i;
s2a = l4a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
return Ok(Value::Void);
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
let mut l4a: Ref = None;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$typeAdapter", "Lcom/google/gson/TypeAdapter;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 20; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$isPrimitive", "Z", &s0a)?.i();
if s0i != 0 { pc = 92; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$blockInaccessible", "Z", &s0a)?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "field", "Ljava/lang/reflect/Field;", &s1a)?.r();
rt.init("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory").and_then(|()| rt.enter(crate::m5_library_gson::c148::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 83; continue 'run;
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "val$isStaticFinalField", "Z", &s0a)?.i();
if s0i == 0 { pc = 83; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "field", "Ljava/lang/reflect/Field;", &s0a)?.r();
s1i = 0i32;
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m5_library_gson::c201::m3, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l4a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Cannot set value of 'static final' "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
83 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2", "field", "Ljava/lang/reflect/Field;", &s0a)?.r();
s1a = l2a.clone();
s2a = l3a.clone();
rt.invoke(Call::Virtual, "java/lang/reflect/Field", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 92; continue 'run;
}
92 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$2",
    super_name: "com/google/gson/internal/bind/ReflectiveTypeAdapterFactory$BoundField",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory;Ljava/lang/String;Ljava/lang/reflect/Field;ZLjava/lang/reflect/Method;Lcom/google/gson/TypeAdapter;Lcom/google/gson/TypeAdapter;ZZ)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readIntoArray", descriptor: "(Lcom/google/gson/stream/JsonReader;I[Ljava/lang/Object;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readIntoField", descriptor: "(Lcom/google/gson/stream/JsonReader;Ljava/lang/Object;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$blockInaccessible", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$accessor", descriptor: "Ljava/lang/reflect/Method;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$writeTypeAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$typeAdapter", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$isPrimitive", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$isStaticFinalField", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/gson/internal/bind/ReflectiveTypeAdapterFactory;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
