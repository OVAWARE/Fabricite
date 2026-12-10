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
rt.enter(crate::m1_library_gson::c193::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s5j: i64 = 0i64;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s6j: i64 = 0i64;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s7j: i64 = 0i64;
let mut s8i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/GregorianCalendar")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = 0i32;
s2j = rt.array_load(&s2a, s3i)?.j();
s2i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s2j)]))?.i();
s3a = l1a.clone();
s4i = 1i32;
s3j = rt.array_load(&s3a, s4i)?.j();
s3i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s3j)]))?.i();
s4a = l1a.clone();
s5i = 2i32;
s4j = rt.array_load(&s4a, s5i)?.j();
s4i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s4j)]))?.i();
s5a = l1a.clone();
s6i = 3i32;
s5j = rt.array_load(&s5a, s6i)?.j();
s5i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s5j)]))?.i();
s6a = l1a.clone();
s7i = 4i32;
s6j = rt.array_load(&s6a, s7i)?.j();
s6i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s6j)]))?.i();
s7a = l1a.clone();
s8i = 5i32;
s7j = rt.array_load(&s7a, s8i)?.j();
s7i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c194::m12, &[Value::J(s7j)]))?.i();
rt.invoke(Call::Special, "java/util/GregorianCalendar", "<init>", "(IIIIII)V", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i), Value::I(s5i), Value::I(s6i), Value::I(s7i)])?;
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
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 6i32;
s0a = rt.new_array(b'J', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l1a.clone();
s4i = 1i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l1a.clone();
s4i = 2i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = l1a.clone();
s4i = 5i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = l1a.clone();
s4i = 11i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = l1a.clone();
s4i = 12i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
s3j = s3i as i64;
rt.array_store(&s1a, s2i, Value::J(s3j))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = l1a.clone();
s4i = 13i32;
s3i = rt.invoke(Call::Virtual, "java/util/Calendar", "get", "(I)I", &[Value::R(s3a.clone()), Value::I(s4i)])?.i();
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
s1a = rt.check_cast(s1a.take(), "java/util/Calendar")?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$27", "integerValues", "(Ljava/util/Calendar;)[J", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$27", "create", "([J)Ljava/util/Calendar;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TypeAdapters$27",
    super_name: "com/google/gson/internal/bind/TypeAdapters$IntegerFieldsTypeAdapter",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x80, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "([J)Ljava/util/Calendar;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerValues", descriptor: "(Ljava/util/Calendar;)[J", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerValues", descriptor: "(Ljava/lang/Object;)[J", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "([J)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/gson/internal/bind/TypeAdapters$IntegerFieldsTypeAdapter<Ljava/util/Calendar;>;"), annotations: &[] },
    record: &[],
};
