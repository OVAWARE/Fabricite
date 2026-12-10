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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "dateClass", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "dateClass", "Ljava/lang/Class;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/DefaultDateTypeAdapter")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4a = l1a.clone();
s5a = None;
rt.enter(crate::m5_library_gson::c104::m9, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s0a = rt.enter(crate::m5_library_gson::c103::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/bind/DefaultDateTypeAdapter")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s4i = l1i;
s5i = l2i;
s6a = None;
rt.enter(crate::m5_library_gson::c104::m8, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i), Value::R(s6a.clone())])?;
s0a = rt.enter(crate::m5_library_gson::c103::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType$1")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("java/util/Date"));
rt.enter(crate::m5_library_gson::c102::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType", "DATE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/DefaultDateTypeAdapter$DateType",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Class;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(Ljava/lang/Class<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/util/Date;)Ljava/util/Date;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(Ljava/util/Date;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "createFactory", descriptor: "(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/bind/DefaultDateTypeAdapter<TT;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "createAdapterFactory", descriptor: "(Ljava/lang/String;)Lcom/google/gson/TypeAdapterFactory;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createAdapterFactory", descriptor: "(II)Lcom/google/gson/TypeAdapterFactory;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DATE", descriptor: "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<Ljava/util/Date;>;"), annotations: &[] } }, FieldInfo { name: "dateClass", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<TT;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/util/Date;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
