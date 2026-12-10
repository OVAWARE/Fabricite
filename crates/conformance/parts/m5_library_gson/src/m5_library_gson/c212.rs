#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m5_library_gson::c212::m3, &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/reflect/TypeToken", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m6, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/reflect/TypeToken", "rawType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/google/gson/reflect/TypeToken", "hashCode", &s0a, Value::I(s1i))?;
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
let mut s1i: i32 = 0i32;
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
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/Type")?;
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m5, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/reflect/TypeToken", "type", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m6, &[Value::R(s1a.clone())]))?.r();
rt.put_field("com/google/gson/reflect/TypeToken", "rawType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/google/gson/reflect/TypeToken", "hashCode", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("gson.allowCapturingTypeVariables"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("true"));
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = 1i32;
pc = 18; continue 'run;
}
17 => {
s0i = 0i32;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::I(s0i));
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 58; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = Some(Obj::class("com/google/gson/reflect/TypeToken"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m5, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m2, &[]))?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l3a.clone();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
pc = 53; continue 'run;
}
53 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
55 => {
pc = 95; continue 'run;
}
58 => {
s0a = l1a.clone();
s1a = Some(Obj::class("com/google/gson/reflect/TypeToken"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 95; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("TypeToken must be created with a type argument: new TypeToken<...>() {}; When using code shrinkers (ProGuard, R8, ...) make sure that generic signatures are preserved.\nSee "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("type-token-raw"));
s3a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m5_library_gson::c91::m1, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
95 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Must only create direct subclasses of TypeToken"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 71; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l1a = s0a.take();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("TypeToken type argument must not contain a type variable; captured type variable "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" declared by "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("\nSee "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("typetoken-type-variable"));
s3a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m5_library_gson::c91::m1, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
71 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 93; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
pc = 262; continue 'run;
}
93 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 161; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 120; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l2a.clone();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
pc = 120; continue 'run;
}
120 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 134; continue 'run;
}
134 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 158; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l6a.clone();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
l5i = l5i.wrapping_add(1i32);
pc = 134; continue 'run;
}
158 => {
pc = 262; continue 'run;
}
161 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 248; continue 'run; }
pc = 168; continue 'run;
}
168 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 186; continue 'run;
}
186 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 209; continue 'run; }
pc = 192; continue 'run;
}
192 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
l4i = l4i.wrapping_add(1i32);
pc = 186; continue 'run;
}
209 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 222; continue 'run;
}
222 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 245; continue 'run; }
pc = 228; continue 'run;
}
228 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l5a.clone();
rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m4, &[Value::R(s0a.clone())]))?;
l4i = l4i.wrapping_add(1i32);
pc = 222; continue 'run;
}
245 => {
pc = 262; continue 'run;
}
248 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 262; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("TypeToken captured `null` as type argument; probably a compiler / runtime bug"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
262 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "rawType", "Ljava/lang/Class;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "isAssignableFrom", "(Ljava/lang/reflect/Type;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "rawType", "Ljava/lang/Class;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m6, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
41 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 70; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/ParameterizedType")?;
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s3a.clone())])?;
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
return Ok(Value::I(s0i));
}
70 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 114; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "rawType", "Ljava/lang/Class;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m6, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 112; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/GenericArrayType")?;
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 112; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0i = 1i32;
pc = 113; continue 'run;
}
112 => {
s0i = 0i32;
pc = 113; continue 'run;
}
113 => {
return Ok(Value::I(s0i));
}
114 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1i = 3i32;
s1a = rt.new_ref_array("java/lang/Class", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = Some(Obj::class("java/lang/Class"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 1i32;
s4a = Some(Obj::class("java/lang/reflect/ParameterizedType"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s2a = s1a.clone(); 
s3i = 2i32;
s4a = Some(Obj::class("java/lang/reflect/GenericArrayType"));
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "isAssignableFrom", "(Ljava/lang/reflect/Type;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 86; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
l3a = s0a.take();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 70; continue 'run;
}
36 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 70; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l4a = s0a.take();
pc = 49; continue 'run;
}
49 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 49; continue 'run;
}
67 => {
s0a = l4a.clone();
l3a = s0a.take();
pc = 70; continue 'run;
}
70 => {
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/ParameterizedType")?;
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s3a.clone())])?;
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
return Ok(Value::I(s0i));
}
86 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m6, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 37; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l4a = s0a.take();
pc = 37; continue 'run;
}
37 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 152; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 60; continue 'run;
}
60 => {
s0i = l7i;
s1a = l5a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 140; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l6a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l9a = s0a.take();
pc = 82; continue 'run;
}
82 => {
s0a = l8a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 118; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l8a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l10a = s0a.take();
s0a = l2a.clone();
s1a = l10a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/Type")?;
l8a = s0a.take();
pc = 82; continue 'run;
}
118 => {
s0a = l2a.clone();
s1a = l9a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7i = l7i.wrapping_add(1i32);
pc = 60; continue 'run;
}
140 => {
s0a = l4a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 152; continue 'run; }
pc = 150; continue 'run;
}
150 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
152 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericInterfaces", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.array_length(&s0a)?;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 166; continue 'run;
}
166 => {
s0i = l7i;
s1i = l6i;
if s0i >= s1i { pc = 205; continue 'run; }
pc = 173; continue 'run;
}
173 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1a = l1a.clone();
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i == 0 { pc = 199; continue 'run; }
pc = 197; continue 'run;
}
197 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
199 => {
l7i = l7i.wrapping_add(1i32);
pc = 166; continue 'run;
}
205 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s2a = rt.new_object("java/util/HashMap")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
pc = 36; continue 'run;
}
36 => {
s0i = l5i;
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 67; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l4a.clone();
s2i = l5i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l2a.clone();
s0i = rt.init("com/google/gson/reflect/TypeToken").and_then(|()| rt.enter(crate::m5_library_gson::c212::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.i();
if s0i != 0 { pc = 61; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
61 => {
l5i = l5i.wrapping_add(1i32);
pc = 36; continue 'run;
}
67 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
69 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Unsupported type, expected one of: "));
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l1a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
pc = 19; continue 'run;
}
19 => {
s0i = l5i;
s1i = l4i;
if s0i >= s1i { pc = 53; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l3a.clone();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
l6a = s0a.take();
s0a = l2a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5i = l5i.wrapping_add(1i32);
pc = 19; continue 'run;
}
53 => {
s0a = l2a.clone();
s1a = Some(rt.intern("but got: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(", for type token: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 37; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/reflect/TypeVariable")?;
s2a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = 1i32;
pc = 42; continue 'run;
}
41 => {
s0i = 0i32;
pc = 42; continue 'run;
}
42 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/reflect/TypeToken", "hashCode", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/reflect/TypeToken"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/google/gson/reflect/TypeToken")?;
s1a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s1a)?.r();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
pc = 29; continue 'run;
}
28 => {
s0i = 0i32;
pc = 29; continue 'run;
}
29 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/reflect/TypeToken", "type", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m5_library_gson::c65::m9, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/reflect/TypeToken")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c212::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/reflect/TypeToken")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c212::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/reflect/TypeToken",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isCapturingTypeVariablesForbidden", descriptor: "()Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTypeTokenTypeArgument", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "verifyNoTypeVariable", descriptor: "(Ljava/lang/reflect/Type;)V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRawType", descriptor: "()Ljava/lang/Class;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Ljava/lang/Class<-TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAssignableFrom", descriptor: "(Ljava/lang/Class;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isAssignableFrom", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isAssignableFrom", descriptor: "(Lcom/google/gson/reflect/TypeToken;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/reflect/TypeToken<*>;)Z"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isAssignableFrom", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/GenericArrayType;)Z", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAssignableFrom", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/ParameterizedType;Ljava/util/Map;)Z", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/reflect/ParameterizedType;Ljava/util/Map<Ljava/lang/String;Ljava/lang/reflect/Type;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "typeEquals", descriptor: "(Ljava/lang/reflect/ParameterizedType;Ljava/lang/reflect/ParameterizedType;Ljava/util/Map;)Z", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/ParameterizedType;Ljava/lang/reflect/ParameterizedType;Ljava/util/Map<Ljava/lang/String;Ljava/lang/reflect/Type;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "buildUnsupportedTypeException", descriptor: "(Ljava/lang/reflect/Type;[Ljava/lang/Class;)Ljava/lang/IllegalArgumentException;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8a, signature: Some("(Ljava/lang/reflect/Type;[Ljava/lang/Class<*>;)Ljava/lang/IllegalArgumentException;"), annotations: &[] }, default: None },
        MethodInfo { name: "matches", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;Ljava/util/Map;)Z", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;Ljava/util/Map<Ljava/lang/String;Ljava/lang/reflect/Type;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/reflect/TypeToken;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Lcom/google/gson/reflect/TypeToken<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getParameterized", descriptor: "(Ljava/lang/reflect/Type;[Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/reflect/Type;[Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getArray", descriptor: "(Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Lcom/google/gson/reflect/TypeToken<*>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "rawType", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<-TT;>;"), annotations: &[] } }, FieldInfo { name: "type", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "hashCode", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
