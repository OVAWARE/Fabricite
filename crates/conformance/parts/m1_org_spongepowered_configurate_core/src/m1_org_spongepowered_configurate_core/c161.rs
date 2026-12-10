#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/UUID"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c148::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "[J"));
if s0i == 0 { pc = 32; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "[J")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 2i32;
if s0i != s1i { pc = 32; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = rt.new_object("java/util/UUID")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3i = 0i32;
s2j = rt.array_load(&s2a, s3i)?.j();
s3a = l3a.clone();
s4i = 1i32;
s3j = rt.array_load(&s3a, s4i)?.j();
rt.invoke(Call::Special, "java/util/UUID", "<init>", "(JJ)V", &[Value::R(s1a.clone()), Value::J(s2j), Value::J(s3j)])?;
return Ok(Value::R(s0a.clone()));
}
32 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 32i32;
if s0i != s1i { pc = 118; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = 36i32;
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
s1a = l3a.clone();
s2i = 0i32;
s3i = 8i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1i = 45i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l3a.clone();
s2i = 8i32;
s3i = 12i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1i = 45i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l3a.clone();
s2i = 12i32;
s3i = 16i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1i = 45i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l3a.clone();
s2i = 16i32;
s3i = 20i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1i = 45i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l3a.clone();
s2i = 20i32;
s3i = 32i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 118; continue 'run;
}
118 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Static, "java/util/UUID", "fromString", "(Ljava/lang/String;)Ljava/util/UUID;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
123 => {
l4a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = Some(rt.intern("UUID"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 123; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/UUID", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/util/UUID")?;
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/UuidSerializer", "serialize", "(Ljava/util/UUID;Ljava/util/function/Predicate;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/UuidSerializer", "deserialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/util/UUID;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/UuidSerializer",
    super_name: "org/spongepowered/configurate/serialize/ScalarSerializer",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/util/UUID;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/util/UUID;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/UUID;Ljava/util/function/Predicate<Ljava/lang/Class<*>;>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/Object;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DASH", descriptor: "C", is_static: true, constant: Some(Constant::Int(45)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/util/UUID;>;"), annotations: &[] },
    record: &[],
};
