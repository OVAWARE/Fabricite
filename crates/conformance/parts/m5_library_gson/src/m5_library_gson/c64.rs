#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i <= s1i { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("At most one lower bound is supported"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i == s1i { pc = 36; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Exactly one upper bound must be specified"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i != s1i { pc = 92; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l2a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m20, &[Value::R(s0a.clone())]))?;
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = Some(Obj::class("java/lang/Object"));
if Rt::strings_equal(&s0a, &s1a) { pc = 73; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("When lower bound is specified, upper bound must be Object"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
73 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m5, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Object"));
rt.put_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", &s0a, Value::R(s1a.clone()))?;
pc = 120; continue 'run;
}
92 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m20, &[Value::R(s0a.clone())]))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m5, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", &s0a, Value::R(s1a.clone()))?;
pc = 120; continue 'run;
}
120 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", "Ljava/lang/reflect/Type;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s0a)?.r();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
pc = 24; continue 'run;
}
21 => {
s0a = rt.get_static("com/google/gson/internal/GsonTypes", "EMPTY_TYPE_ARRAY", "[Ljava/lang/reflect/Type;")?.r();
pc = 24; continue 'run;
}
24 => {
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/WildcardType")?;
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s0a)?.r();
if s0a.is_none() { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 31i32;
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
pc = 21; continue 'run;
}
20 => {
s0i = 1i32;
pc = 21; continue 'run;
}
21 => {
s1i = 31i32;
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", "Ljava/lang/reflect/Type;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s0a)?.r();
if s0a.is_none() { pc = 33; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("? super "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "lowerBound", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m9, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = Some(Obj::class("java/lang/Object"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 45; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = Some(rt.intern("?"));
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("? extends "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/GsonTypes$WildcardTypeImpl", "upperBound", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m9, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/GsonTypes$WildcardTypeImpl",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/WildcardType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/reflect/Type;[Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUpperBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLowerBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "upperBound", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "lowerBound", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
