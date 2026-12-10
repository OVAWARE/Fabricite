#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1d = f64::from_bits(0xbff0000000000000);
rt.put_field("com/google/gson/internal/Excluder", "version", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1i = 136i32;
rt.put_field("com/google/gson/internal/Excluder", "modifiers", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/internal/Excluder", "serializeInnerClasses", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.put_field("com/google/gson/internal/Excluder", "serializationStrategies", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.put_field("com/google/gson/internal/Excluder", "deserializationStrategies", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.invoke(Call::Special, "java/lang/Object", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/gson/internal/Excluder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
8 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/CloneNotSupportedException") { s0a = Some(thrown.0); pc = 8; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1d = l1d;
rt.put_field("com/google/gson/internal/Excluder", "version", &s0a, Value::D(s1d))?;
s0a = l3a.clone();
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
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/internal/Excluder", "modifiers", &s0a, Value::I(s1i))?;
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
if s0i >= s1i { pc = 49; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l3a.clone();
s1i = l5i;
s0i = rt.array_load(&s0a, s1i)?.i();
l6i = s0i;
s0a = l2a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/Excluder", "modifiers", "I", &s1a)?.i();
s2i = l6i;
s1i = s1i | s2i;
rt.put_field("com/google/gson/internal/Excluder", "modifiers", &s0a, Value::I(s1i))?;
l5i = l5i.wrapping_add(1i32);
pc = 19; continue 'run;
}
49 => {
s0a = l2a.clone();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/internal/Excluder", "serializeInnerClasses", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/internal/Excluder", "requireExpose", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0i = l2i;
if s0i == 0 { pc = 38; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l4a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/Excluder", "serializationStrategies", "Ljava/util/List;", &s3a)?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/google/gson/internal/Excluder", "serializationStrategies", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "serializationStrategies", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 38; continue 'run;
}
38 => {
s0i = l3i;
if s0i == 0 { pc = 70; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l4a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/internal/Excluder", "deserializationStrategies", "Ljava/util/List;", &s3a)?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("com/google/gson/internal/Excluder", "deserializationStrategies", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "deserializationStrategies", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 70; continue 'run;
}
70 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2i = 1i32;
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "excludeClass", "(Ljava/lang/Class;Z)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l4i = s0i;
s0a = l0a.clone();
s1a = l3a.clone();
s2i = 0i32;
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "excludeClass", "(Ljava/lang/Class;Z)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l5i = s0i;
s0i = l4i;
if s0i != 0 { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0i = l5i;
if s0i != 0 { pc = 33; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = rt.new_object("com/google/gson/internal/Excluder$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l5i;
s4i = l4i;
s5a = l1a.clone();
s6a = l2a.clone();
rt.enter(crate::m1_library_gson::c59::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/Excluder", "modifiers", "I", &s0a)?.i();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getModifiers", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i & s1i;
if s0i == 0 { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
14 => {
s0a = l0a.clone();
s0d = rt.get_field("com/google/gson/internal/Excluder", "version", "D", &s0a)?.d();
s1d = f64::from_bits(0xbff0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 52; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(Obj::class("com/google/gson/annotations/Since"));
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/annotations/Since")?;
s2a = l1a.clone();
s3a = Some(Obj::class("com/google/gson/annotations/Until"));
s2a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/google/gson/annotations/Until")?;
s0i = rt.enter(crate::m1_library_gson::c60::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 52; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
52 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "isSynthetic", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 61; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
61 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/Excluder", "requireExpose", "Z", &s0a)?.i();
if s0i == 0 { pc = 109; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l1a.clone();
s1a = Some(Obj::class("com/google/gson/annotations/Expose"));
s0a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/annotations/Expose")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 107; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = l2i;
if s0i == 0 { pc = 98; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/google/gson/annotations/Expose", "serialize", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 109; continue 'run; }
pc = 95; continue 'run;
}
95 => {
pc = 107; continue 'run;
}
98 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/google/gson/annotations/Expose", "deserialize", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 109; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
109 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getType", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "excludeClass", "(Ljava/lang/Class;Z)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == 0 { pc = 123; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
123 => {
s0i = l2i;
if s0i == 0 { pc = 134; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "serializationStrategies", "Ljava/util/List;", &s0a)?.r();
pc = 138; continue 'run;
}
134 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "deserializationStrategies", "Ljava/util/List;", &s0a)?.r();
pc = 138; continue 'run;
}
138 => {
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 205; continue 'run; }
pc = 148; continue 'run;
}
148 => {
s0a = rt.new_object("com/google/gson/FieldAttributes")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(calcite_modkit::linked!("m1_library_gson::c1::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 166; continue 'run;
}
166 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 205; continue 'run; }
pc = 176; continue 'run;
}
176 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/ExclusionStrategy")?;
l6a = s0a.take();
s0a = l6a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Interface, "com/google/gson/ExclusionStrategy", "shouldSkipField", "(Lcom/google/gson/FieldAttributes;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 202; continue 'run; }
pc = 200; continue 'run;
}
200 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
202 => {
pc = 166; continue 'run;
}
205 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0d = rt.get_field("com/google/gson/internal/Excluder", "version", "D", &s0a)?.d();
s1d = f64::from_bits(0xbff0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 38; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(Obj::class("com/google/gson/annotations/Since"));
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/gson/annotations/Since")?;
s2a = l1a.clone();
s3a = Some(Obj::class("com/google/gson/annotations/Until"));
s2a = rt.invoke(Call::Virtual, "java/lang/Class", "getAnnotation", "(Ljava/lang/Class;)Ljava/lang/annotation/Annotation;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/google/gson/annotations/Until")?;
s0i = rt.enter(crate::m1_library_gson::c60::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/Excluder", "serializeInnerClasses", "Z", &s0a)?.i();
if s0i != 0 { pc = 54; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l1a.clone();
s0i = rt.init("com/google/gson/internal/Excluder").and_then(|()| rt.enter(crate::m1_library_gson::c60::m10, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
54 => {
s0i = l2i;
if s0i != 0 { pc = 76; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = Some(Obj::class("java/lang/Enum"));
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 76; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l1a.clone();
s0i = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m8, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 74; continue 'run;
}
74 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
76 => {
s0i = l2i;
if s0i == 0 { pc = 87; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "serializationStrategies", "Ljava/util/List;", &s0a)?.r();
pc = 91; continue 'run;
}
87 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/Excluder", "deserializationStrategies", "Ljava/util/List;", &s0a)?.r();
pc = 91; continue 'run;
}
91 => {
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 100; continue 'run;
}
100 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 138; continue 'run; }
pc = 110; continue 'run;
}
110 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/ExclusionStrategy")?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "com/google/gson/ExclusionStrategy", "shouldSkipClass", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 135; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
135 => {
pc = 100; continue 'run;
}
138 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isMemberClass", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m7, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
pc = 19; continue 'run;
}
18 => {
s0i = 0i32;
pc = 19; continue 'run;
}
19 => {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.enter(crate::m1_library_gson::c60::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.enter(crate::m1_library_gson::c60::m13, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 1i32;
pc = 21; continue 'run;
}
20 => {
s0i = 0i32;
pc = 21; continue 'run;
}
21 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 26; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "com/google/gson/annotations/Since", "value", "()D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0a = l0a.clone();
s0d = rt.get_field("com/google/gson/internal/Excluder", "version", "D", &s0a)?.d();
s1d = l2d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i < 0 { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 1i32;
pc = 25; continue 'run;
}
24 => {
s0i = 0i32;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::I(s0i));
}
26 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 26; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0d = rt.invoke(Call::Interface, "com/google/gson/annotations/Until", "value", "()D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0a = l0a.clone();
s0d = rt.get_field("com/google/gson/internal/Excluder", "version", "D", &s0a)?.d();
s1d = l2d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 24; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 1i32;
pc = 25; continue 'run;
}
24 => {
s0i = 0i32;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::I(s0i));
}
26 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/Excluder", "clone", "()Lcom/google/gson/internal/Excluder;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/Excluder")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c60::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/Excluder", "DEFAULT", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/Excluder",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory", "java/lang/Cloneable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withVersion", descriptor: "(D)Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withModifiers", descriptor: "([I)Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "disableInnerClassSerialization", descriptor: "()Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "excludeFieldsWithoutExposeAnnotation", descriptor: "()Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withExclusionStrategy", descriptor: "(Lcom/google/gson/ExclusionStrategy;ZZ)Lcom/google/gson/internal/Excluder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "excludeField", descriptor: "(Ljava/lang/reflect/Field;Z)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "excludeClass", descriptor: "(Ljava/lang/Class;Z)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Class<*>;Z)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isInnerClass", descriptor: "(Ljava/lang/Class;)Z", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isValidVersion", descriptor: "(Lcom/google/gson/annotations/Since;Lcom/google/gson/annotations/Until;)Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isValidSince", descriptor: "(Lcom/google/gson/annotations/Since;)Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isValidUntil", descriptor: "(Lcom/google/gson/annotations/Until;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clone", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "IGNORE_VERSIONS", descriptor: "D", is_static: true, constant: Some(Constant::Double(f64::from_bits(0xbff0000000000000))), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT", descriptor: "Lcom/google/gson/internal/Excluder;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "version", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "modifiers", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "serializeInnerClasses", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "requireExpose", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "serializationStrategies", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/List<Lcom/google/gson/ExclusionStrategy;>;"), annotations: &[] } }, FieldInfo { name: "deserializationStrategies", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Ljava/util/List<Lcom/google/gson/ExclusionStrategy;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
