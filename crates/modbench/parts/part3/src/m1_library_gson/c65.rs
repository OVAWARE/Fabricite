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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s0a = rt.new_object("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m1_library_gson::c63::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/GsonTypes$GenericArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m1_library_gson::c62::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 29; continue 'run;
}
20 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l1a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("com/google/gson/internal/GsonTypes$WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = rt.get_static("com/google/gson/internal/GsonTypes", "EMPTY_TYPE_ARRAY", "[Ljava/lang/reflect/Type;")?.r();
rt.enter(crate::m1_library_gson::c64::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 29; continue 'run;
}
20 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l1a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("com/google/gson/internal/GsonTypes$WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/reflect/Type", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = l1a.clone();
rt.enter(crate::m1_library_gson::c64::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 38; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 36; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("com/google/gson/internal/GsonTypes$GenericArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s2a.clone())])?.r();
s2a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m5, &[Value::R(s2a.clone())]))?.r();
rt.enter(crate::m1_library_gson::c62::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 37; continue 'run;
}
36 => {
s0a = l1a.clone();
pc = 37; continue 'run;
}
37 => {
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 79; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l1a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/GsonTypes$ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s3a = rt.check_cast(s3a.take(), "java/lang/Class")?;
s4a = l1a.clone();
s4a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m1_library_gson::c63::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
79 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 105; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l1a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/GsonTypes$GenericArrayTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c62::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
105 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 137; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l1a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/GsonTypes$WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m1_library_gson::c64::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
137 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 65; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m6, &[Value::R(s0a.clone())]))?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
65 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 75; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0a = Some(Obj::class("java/lang/Object"));
return Ok(Value::R(s0a.clone()));
}
75 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 119; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0i = rt.get_static("com/google/gson/internal/GsonTypes", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 112; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i == s1i { pc = 112; continue 'run; }
pc = 104; continue 'run;
}
104 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
112 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m6, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
119 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 128; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = Some(rt.intern("null"));
pc = 135; continue 'run;
}
128 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 135; continue 'run;
}
135 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected a Class, ParameterizedType, or GenericArrayType, but <"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("> is of type "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 20; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
20 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 106; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
36 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0i = 1i32;
pc = 105; continue 'run;
}
104 => {
s0i = 0i32;
pc = 105; continue 'run;
}
105 => {
return Ok(Value::I(s0i));
}
106 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 148; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i != 0 { pc = 122; continue 'run; }
pc = 120; continue 'run;
}
120 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
122 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
148 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 216; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i != 0 { pc = 164; continue 'run; }
pc = 162; continue 'run;
}
162 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
164 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 214; continue 'run; }
pc = 192; continue 'run;
}
192 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 214; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0i = 1i32;
pc = 215; continue 'run;
}
214 => {
s0i = 0i32;
pc = 215; continue 'run;
}
215 => {
return Ok(Value::I(s0i));
}
216 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 284; continue 'run; }
pc = 223; continue 'run;
}
223 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i != 0 { pc = 232; continue 'run; }
pc = 230; continue 'run;
}
230 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
232 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 282; continue 'run; }
pc = 260; continue 'run;
}
260 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 282; continue 'run; }
pc = 278; continue 'run;
}
278 => {
s0i = 1i32;
pc = 283; continue 'run;
}
282 => {
s0i = 0i32;
pc = 283; continue 'run;
}
283 => {
return Ok(Value::I(s0i));
}
284 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 21; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 21; continue 'run;
}
21 => {
return Ok(Value::R(s0a.clone()));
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
let mut l4i: i32 = 0i32;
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
s0a = l2a.clone();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getInterfaces", "()[Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
pc = 26; continue 'run;
}
26 => {
s0i = l4i;
s1i = l5i;
if s0i >= s1i { pc = 82; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 49; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericInterfaces", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
49 => {
s0a = l2a.clone();
s1a = l3a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericInterfaces", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l3a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = l2a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
76 => {
l4i = l4i.wrapping_add(1i32);
pc = 26; continue 'run;
}
82 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 133; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Object"));
if Rt::strings_equal(&s0a, &s1a) { pc = 133; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getSuperclass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l2a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 110; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
110 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 128; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getGenericSuperclass", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s2a = l2a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
128 => {
s0a = l3a.clone();
l1a = s0a.take();
pc = 89; continue 'run;
}
133 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0i = rt.get_static("com/google/gson/internal/GsonTypes", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 37; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i == s1i { pc = 37; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
37 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l0a = s0a.take();
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 80; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not the same as or a subtype of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
80 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
s2a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m10, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]))?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
pc = 26; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(Obj::class("java/util/Collection"));
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = Some(Obj::class("java/lang/Object"));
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("java/util/Properties"));
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 24; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(Obj::class("java/lang/String"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(Obj::class("java/lang/String"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
24 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(Obj::class("java/util/Map"));
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s1a = l1a.clone();
s2a = l2a.clone();
s3a = rt.new_object("java/util/HashMap")?;
s4a = s3a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s4a.clone())])?;
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l4a = s0a.take();
pc = 3; continue 'run;
}
3 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/TypeVariable"));
if s0i == 0 { pc = 90; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/TypeVariable")?;
l5a = s0a.take();
s0a = l3a.clone();
s1a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/Type")?;
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 49; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l6a.clone();
s1a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
pc = 48; continue 'run;
}
46 => {
s0a = l6a.clone();
pc = 48; continue 'run;
}
48 => {
return Ok(Value::R(s0a.clone()));
}
49 => {
s0a = l3a.clone();
s1a = l5a.clone();
s2a = rt.get_static("java/lang/Void", "TYPE", "Ljava/lang/Class;")?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
if s0a.is_some() { pc = 70; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l5a.clone();
l4a = s0a.take();
pc = 70; continue 'run;
}
70 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l5a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l5a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 87; continue 'run; }
pc = 84; continue 'run;
}
84 => {
pc = 493; continue 'run;
}
87 => {
pc = 3; continue 'run;
}
90 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 154; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 154; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getComponentType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l7a = s0a.take();
s0a = l6a.clone();
s1a = l7a.clone();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 145; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = l5a.clone();
pc = 150; continue 'run;
}
145 => {
s0a = l7a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m2, &[Value::R(s0a.clone())]))?.r();
pc = 150; continue 'run;
}
150 => {
l2a = s0a.take();
pc = 493; continue 'run;
}
154 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/GenericArrayType"));
if s0i == 0 { pc = 210; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/GenericArrayType")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/GenericArrayType", "getGenericComponentType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l7a = s0a.take();
s0a = l6a.clone();
s1a = l7a.clone();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 201; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s0a = l5a.clone();
pc = 206; continue 'run;
}
201 => {
s0a = l7a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m2, &[Value::R(s0a.clone())]))?.r();
pc = 206; continue 'run;
}
206 => {
l2a = s0a.take();
pc = 493; continue 'run;
}
210 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 379; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l7a = s0a.take();
s0a = l7a.clone();
s1a = l6a.clone();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 256; continue 'run; }
pc = 252; continue 'run;
}
252 => {
s0i = 1i32;
pc = 257; continue 'run;
}
256 => {
s0i = 0i32;
pc = 257; continue 'run;
}
257 => {
l8i = s0i;
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l9a = s0a.take();
s0i = 0i32;
l10i = s0i;
s0i = 0i32;
l11i = s0i;
s0a = l9a.clone();
s0i = rt.array_length(&s0a)?;
l12i = s0i;
pc = 279; continue 'run;
}
279 => {
s0i = l11i;
s1i = l12i;
if s0i >= s1i { pc = 343; continue 'run; }
pc = 286; continue 'run;
}
286 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l9a.clone();
s3i = l11i;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l13a = s0a.take();
s0a = l13a.clone();
s1a = l9a.clone();
s2i = l11i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 337; continue 'run; }
pc = 312; continue 'run;
}
312 => {
s0i = l10i;
if s0i != 0 { pc = 330; continue 'run; }
pc = 317; continue 'run;
}
317 => {
s0a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/Type;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
l9a = s0a.take();
s0i = 1i32;
l10i = s0i;
pc = 330; continue 'run;
}
330 => {
s0a = l9a.clone();
s1i = l11i;
s2a = l13a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 337; continue 'run;
}
337 => {
l11i = l11i.wrapping_add(1i32);
pc = 279; continue 'run;
}
343 => {
s0i = l8i;
if s0i != 0 { pc = 353; continue 'run; }
pc = 348; continue 'run;
}
348 => {
s0i = l10i;
if s0i == 0 { pc = 373; continue 'run; }
pc = 353; continue 'run;
}
353 => {
s0a = l7a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
s2a = l9a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
pc = 375; continue 'run;
}
373 => {
s0a = l5a.clone();
pc = 375; continue 'run;
}
375 => {
l2a = s0a.take();
pc = 493; continue 'run;
}
379 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 493; continue 'run; }
pc = 386; continue 'run;
}
386 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l6a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i != s1i { pc = 450; continue 'run; }
pc = 417; continue 'run;
}
417 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
s3i = 0i32;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1a = l6a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 447; continue 'run; }
pc = 438; continue 'run;
}
438 => {
s0a = l8a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m4, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
pc = 493; continue 'run;
}
447 => {
pc = 487; continue 'run;
}
450 => {
s0a = l7a.clone();
s0i = rt.array_length(&s0a)?;
s1i = 1i32;
if s0i != s1i { pc = 487; continue 'run; }
pc = 457; continue 'run;
}
457 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l7a.clone();
s3i = 0i32;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l8a = s0a.take();
s0a = l8a.clone();
s1a = l7a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 487; continue 'run; }
pc = 478; continue 'run;
}
478 => {
s0a = l8a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m3, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
pc = 493; continue 'run;
}
487 => {
s0a = l5a.clone();
l2a = s0a.take();
pc = 493; continue 'run;
}
493 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 508; continue 'run; }
pc = 498; continue 'run;
}
498 => {
s0a = l3a.clone();
s1a = l4a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 508; continue 'run;
}
508 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m19, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 51; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s0i = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
l5i = s0i;
s0a = l4a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = l5i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
pc = 5; continue 'run;
}
5 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 28; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
22 => {
l2i = l2i.wrapping_add(1i32);
pc = 5; continue 'run;
}
28 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getGenericDeclaration", "()Ljava/lang/reflect/GenericDeclaration;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
pc = 22; continue 'run;
}
21 => {
s0a = None;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 27; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 27; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Primitive type is not allowed"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
27 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 35; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 33; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
if s0a.is_none() { pc = 33; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = 1i32;
pc = 34; continue 'run;
}
33 => {
s0i = 0i32;
pc = 34; continue 'run;
}
34 => {
return Ok(Value::I(s0i));
}
35 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("com/google/gson/internal/GsonTypes"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("com/google/gson/internal/GsonTypes", "$assertionsDisabled", Value::I(s0i))?;
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
rt.put_static("com/google/gson/internal/GsonTypes", "EMPTY_TYPE_ARRAY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/GsonTypes",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newParameterizedTypeWithOwner", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/ParameterizedType;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/ParameterizedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "arrayOf", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/GenericArrayType;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subtypeOf", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/WildcardType;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "supertypeOf", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/WildcardType;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canonicalize", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRawType", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Class;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;)Ljava/lang/Class<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equal", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "typeToString", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/String;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getGenericSupertype", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSupertype", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getArrayComponentType", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getCollectionElementType", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "getMapKeyAndValueTypes", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)[Ljava/lang/reflect/Type;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)[Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolve", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;Ljava/lang/reflect/Type;Ljava/util/Map;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;Ljava/lang/reflect/Type;Ljava/util/Map<Ljava/lang/reflect/TypeVariable<*>;Ljava/lang/reflect/Type;>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "resolveTypeVariable", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;Ljava/lang/reflect/TypeVariable;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;Ljava/lang/reflect/TypeVariable<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)I", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "declaringClassOf", descriptor: "(Ljava/lang/reflect/TypeVariable;)Ljava/lang/Class;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/TypeVariable<*>;)Ljava/lang/Class<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "checkNotPrimitive", descriptor: "(Ljava/lang/reflect/Type;)V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "requiresOwnerType", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_TYPE_ARRAY", descriptor: "[Ljava/lang/reflect/Type;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
