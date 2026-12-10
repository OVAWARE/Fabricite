#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/MapTypeAdapterFactory", "constructorConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/gson/internal/bind/MapTypeAdapterFactory", "complexMapKeySerialization", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = Some(Obj::class("java/util/Map"));
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
23 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l5a.clone();
s1i = 1i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s0a = rt.enter(crate::m1_library_gson::c134::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l8a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l8a.clone();
s4a = l6a.clone();
rt.enter(crate::m1_library_gson::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l9a = s0a.take();
s0a = l1a.clone();
s1a = l7a.clone();
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m1_library_gson::c212::m18, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l10a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapterRuntimeTypeWrapper")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l10a.clone();
s4a = l7a.clone();
rt.enter(crate::m1_library_gson::c154::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l11a = s0a.take();
s0i = 0i32;
l12i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/bind/MapTypeAdapterFactory", "constructorConstructor", "Lcom/google/gson/internal/ConstructorConstructor;", &s0a)?.r();
s1a = l2a.clone();
s2i = l12i;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/ConstructorConstructor", "get", "(Lcom/google/gson/reflect/TypeToken;Z)Lcom/google/gson/internal/ObjectConstructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l13a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/MapTypeAdapterFactory$Adapter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l9a.clone();
s4a = l11a.clone();
s5a = l13a.clone();
rt.enter(crate::m1_library_gson::c133::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
l14a = s0a.take();
s0a = l14a.clone();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s1a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s1a = Some(Obj::class("java/lang/Boolean"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN_AS_STRING", "Lcom/google/gson/TypeAdapter;")?.r();
pc = 27; continue 'run;
}
19 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m1_library_gson::c212::m18, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/MapTypeAdapterFactory",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/ConstructorConstructor;Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getKeyAdapter", descriptor: "(Lcom/google/gson/Gson;Ljava/lang/reflect/Type;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/Gson;Ljava/lang/reflect/Type;)Lcom/google/gson/TypeAdapter<*>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "constructorConstructor", descriptor: "Lcom/google/gson/internal/ConstructorConstructor;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "complexMapKeySerialization", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
