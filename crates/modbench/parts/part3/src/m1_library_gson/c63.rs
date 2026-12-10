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
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
if s0a.is_some() { pc = 47; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l2a.clone();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m21, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 47; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Must specify owner type for "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
47 => {
s0a = l0a.clone();
s1a = l1a.clone();
if s1a.is_some() { pc = 56; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s1a = None;
pc = 60; continue 'run;
}
56 => {
s1a = l1a.clone();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m5, &[Value::R(s1a.clone())]))?.r();
pc = 60; continue 'run;
}
60 => {
rt.put_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "ownerType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m5, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "rawType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/Type;", "clone", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/reflect/Type;")?;
rt.put_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", &s0a, Value::R(s1a.clone()))?;
s0i = 0i32;
l4i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
pc = 92; continue 'run;
}
92 => {
s0i = l4i;
s1i = l5i;
if s0i >= s1i { pc = 143; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m20, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s1i = l4i;
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s2a)?.r();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s2a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m5, &[Value::R(s2a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l4i = l4i.wrapping_add(1i32);
pc = 92; continue 'run;
}
143 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/Type;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "rawType", "Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/ParameterizedType")?;
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = 1i32;
pc = 23; continue 'run;
}
22 => {
s0i = 0i32;
pc = 23; continue 'run;
}
23 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "hashCode", "([Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "rawType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.init("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl").and_then(|()| rt.enter(crate::m1_library_gson::c63::m5, &[Value::R(s1a.clone())]))?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "rawType", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m9, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = 30i32;
s3i = l1i;
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
s2i = s2i.wrapping_mul(s3i);
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "rawType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m9, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("<"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s1a)?.r();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m9, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = 1i32;
l3i = s0i;
pc = 63; continue 'run;
}
63 => {
s0i = l3i;
s1i = l1i;
if s0i >= s1i { pc = 93; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l2a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl", "typeArguments", "[Ljava/lang/reflect/Type;", &s1a)?.r();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m9, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 63; continue 'run;
}
93 => {
s0a = l2a.clone();
s1a = Some(rt.intern(">"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/GsonTypes$ParameterizedTypeImpl",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/ParameterizedType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;[Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x80, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;[Ljava/lang/reflect/Type;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getActualTypeArguments", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRawType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOwnerType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCodeOrZero", descriptor: "(Ljava/lang/Object;)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ownerType", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "rawType", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "typeArguments", descriptor: "[Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
