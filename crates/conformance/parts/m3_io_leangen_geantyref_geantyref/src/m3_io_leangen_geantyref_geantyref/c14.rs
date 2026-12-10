#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
s1a = l0a.clone();
s2a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Cannot specify an owner type for a top level class"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 49; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 47; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/reflect/Type", s0i)?;
l2a = s0a.take();
pc = 109; continue 'run;
}
47 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
49 => {
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s1a.clone())])?.r();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 109; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Incorrect number of type arguments for ["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("]: expected "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s3a.clone())])?.r();
s3i = rt.array_length(&s3a)?;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(", but got "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s3i = rt.array_length(&s3a)?;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
109 => {
s0a = l1a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 118; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
118 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 141; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i != 0 { pc = 141; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = l3a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m11, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 141; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
141 => {
s0a = rt.new_object("io/leangen/geantyref/ParameterizedTypeImpl")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m9, &[Value::R(s0a.clone())]))?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l14a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getTypeParameters", "()[Ljava/lang/reflect/TypeVariable;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("io/leangen/geantyref/VarMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c0::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 32; continue 'run;
}
32 => {
s0i = l4i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 274; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0i = rt.array_length(&s0a)?;
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 58; continue 'run;
}
58 => {
s0i = l7i;
s1i = l6i;
if s0i >= s1i { pc = 268; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l5a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
l8a = s0a.take();
s0a = l3a.clone();
s1a = l8a.clone();
s0a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l9a = s0a.take();
s0a = l1a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/WildcardType"));
if s0i == 0 { pc = 232; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/WildcardType")?;
l10a = s0a.take();
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
s0i = rt.array_length(&s0a)?;
l12i = s0i;
s0i = 0i32;
l13i = s0i;
pc = 116; continue 'run;
}
116 => {
s0i = l13i;
s1i = l12i;
if s0i >= s1i { pc = 164; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = l11a.clone();
s1i = l13i;
s0a = rt.array_load(&s0a, s1i)?.r();
l14a = s0a.take();
s0a = l9a.clone();
s1a = l14a.clone();
s0i = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c14::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 158; continue 'run; }
pc = 140; continue 'run;
}
140 => {
s0a = rt.new_object("io/leangen/geantyref/TypeArgumentNotInBoundException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l2a.clone();
s4i = l4i;
s3a = rt.array_load(&s3a, s4i)?.r();
s4a = l8a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c13::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
158 => {
l13i = l13i.wrapping_add(1i32);
pc = 116; continue 'run;
}
164 => {
s0a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
s0i = rt.array_length(&s0a)?;
l12i = s0i;
s0i = 0i32;
l13i = s0i;
pc = 181; continue 'run;
}
181 => {
s0i = l13i;
s1i = l12i;
if s0i >= s1i { pc = 229; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0a = l11a.clone();
s1i = l13i;
s0a = rt.array_load(&s0a, s1i)?.r();
l14a = s0a.take();
s0a = l9a.clone();
s1a = l14a.clone();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 223; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = rt.new_object("io/leangen/geantyref/TypeArgumentNotInBoundException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l2a.clone();
s4i = l4i;
s3a = rt.array_load(&s3a, s4i)?.r();
s4a = l8a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c13::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
223 => {
l13i = l13i.wrapping_add(1i32);
pc = 181; continue 'run;
}
229 => {
pc = 262; continue 'run;
}
232 => {
s0a = l9a.clone();
s1a = l1a.clone();
s2i = l4i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0i = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m19, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 262; continue 'run; }
pc = 244; continue 'run;
}
244 => {
s0a = rt.new_object("io/leangen/geantyref/TypeArgumentNotInBoundException")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s3a = l2a.clone();
s4i = l4i;
s3a = rt.array_load(&s3a, s4i)?.r();
s4a = l8a.clone();
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c13::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
262 => {
l7i = l7i.wrapping_add(1i32);
pc = 58; continue 'run;
}
268 => {
l4i = l4i.wrapping_add(1i32);
pc = 32; continue 'run;
}
274 => {
return Ok(Value::Void);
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
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInterface", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 42; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
42 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = l0a.clone();
if s0a.is_some() { pc = 9; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
9 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m47, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m14, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 78; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Given owner type ["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("] is not appropriate for ["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("]: it should be a subtype of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaringClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
78 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isStatic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 93; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l2a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
93 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("io/leangen/geantyref/GenericArrayTypeImpl").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c16::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("io/leangen/geantyref/WildcardTypeImpl")?;
s1a = s0a.clone(); 
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/reflect/Type", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/lang/Object"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/reflect/Type", s3i)?;
rt.enter(crate::m3_io_leangen_geantyref_geantyref::c22::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("io/leangen/geantyref/TypeFactory", "UNBOUND_WILDCARD", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/TypeFactory",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parameterizedClass", descriptor: "(Ljava/lang/Class;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/Class<*>;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "annotatedClass", descriptor: "(Ljava/lang/Class;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "parameterizedAnnotatedClass", descriptor: "(Ljava/lang/Class;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/Class<*>;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "annotatedInnerClass", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "parameterizedAnnotatedInnerClass", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;[Ljava/lang/annotation/Annotation;[Ljava/lang/reflect/AnnotatedType;)Ljava/lang/reflect/AnnotatedType;"), annotations: &[] }, default: None },
        MethodInfo { name: "parameterizedAnnotatedType", descriptor: "(Ljava/lang/reflect/ParameterizedType;[Ljava/lang/annotation/Annotation;[[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedParameterizedType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "innerClass", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "parameterizedInnerClass", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x89, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;[Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "checkParametersWithinBound", descriptor: "(Ljava/lang/reflect/ParameterizedType;)V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "couldHaveCommonSubtype", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformOwner", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Ljava/lang/reflect/Type;"), annotations: &[] }, default: None },
        MethodInfo { name: "unboundWildcard", descriptor: "()Ljava/lang/reflect/WildcardType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wildcardExtends", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/WildcardType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wildcardSuper", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/WildcardType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arrayOf", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arrayOf", descriptor: "(Ljava/lang/reflect/AnnotatedType;[Ljava/lang/annotation/Annotation;)Ljava/lang/reflect/AnnotatedArrayType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "annotation", descriptor: "(Ljava/lang/Class;Ljava/util/Map;)Ljava/lang/annotation/Annotation;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A::Ljava/lang/annotation/Annotation;>(Ljava/lang/Class<TA;>;Ljava/util/Map<Ljava/lang/String;Ljava/lang/Object;>;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parameterizedAnnotatedInnerClass$0", descriptor: "(I)[Ljava/lang/reflect/Type;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "UNBOUND_WILDCARD", descriptor: "Ljava/lang/reflect/WildcardType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
