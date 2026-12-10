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
rt.enter(crate::m5_library_gson::c193::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 0i32;
s0j = rt.array_load(&s0a, s1i)?.j();
s0i = rt.invoke(Call::Static, "java/lang/Math", "toIntExact", "(J)I", &[Value::J(s0j)])?.i();
s1a = l1a.clone();
s2i = 1i32;
s1j = rt.array_load(&s1a, s2i)?.j();
s1i = rt.invoke(Call::Static, "java/lang/Math", "toIntExact", "(J)I", &[Value::J(s1j)])?.i();
s2a = l1a.clone();
s3i = 2i32;
s2j = rt.array_load(&s2a, s3i)?.j();
s2i = rt.invoke(Call::Static, "java/lang/Math", "toIntExact", "(J)I", &[Value::J(s2j)])?.i();
s3a = l1a.clone();
s4i = 3i32;
s3j = rt.array_load(&s3a, s4i)?.j();
s3i = rt.invoke(Call::Static, "java/lang/Math", "toIntExact", "(J)I", &[Value::J(s3j)])?.i();
s0a = rt.invoke(Call::Static, "java/time/LocalTime", "of", "(IIII)Ljava/time/LocalTime;", &[Value::I(s0i), Value::I(s1i), Value::I(s2i), Value::I(s3i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 4i32;
s0a = rt.new_array(b'J', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/time/LocalTime", "getHour", "()I", &[Value::R(s3a.clone())])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/time/LocalTime", "getMinute", "()I", &[Value::R(s3a.clone())])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/time/LocalTime", "getSecond", "()I", &[Value::R(s3a.clone())])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/time/LocalTime", "getNano", "()I", &[Value::R(s3a.clone())])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/time/LocalTime")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$4", "integerValues", "(Ljava/time/LocalTime;)[J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$4", "create", "([J)Ljava/time/LocalTime;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JavaTimeTypeAdapters$4",
    super_name: "com/google/gson/internal/bind/TypeAdapters$IntegerFieldsTypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x80, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "([J)Ljava/time/LocalTime;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerValues", descriptor: "(Ljava/time/LocalTime;)[J", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerValues", descriptor: "(Ljava/lang/Object;)[J", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "([J)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/internal/bind/TypeAdapters$IntegerFieldsTypeAdapter<Ljava/time/LocalTime;>;"), annotations: &[] },
    record: &[],
};
