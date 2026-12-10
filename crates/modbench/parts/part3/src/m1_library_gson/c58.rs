#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/ConstructorConstructor", "instanceCreators", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/gson/internal/ConstructorConstructor", "useJdkUnsafe", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/ConstructorConstructor", "reflectionFilters", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isInterface", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Interfaces can't be instantiated! Register an InstanceCreator or a TypeAdapter for this type. Interface name: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
35 => {
s0i = l1i;
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isAbstract", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 78; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Abstract classes can't be instantiated! Adjust the R8 configuration or register an InstanceCreator or a TypeAdapter for this type. Class name: "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("\nSee "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("r8-abstract-class"));
s1a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m1_library_gson::c91::m1, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
78 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/ConstructorConstructor", "instanceCreators", "Ljava/util/Map;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/InstanceCreator")?;
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 42; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s3a = l3a.clone();
rt.enter(crate::m1_library_gson::c56::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
42 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/ConstructorConstructor", "instanceCreators", "Ljava/util/Map;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/InstanceCreator")?;
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 74; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$InstanceCreatorConstructor")?;
s1a = s0a.clone(); 
s2a = l6a.clone();
s3a = l3a.clone();
rt.enter(crate::m1_library_gson::c56::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
74 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 90; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l7a.clone();
return Ok(Value::R(s0a.clone()));
}
90 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/ConstructorConstructor", "reflectionFilters", "Ljava/util/List;", &s0a)?.r();
s1a = l4a.clone();
s0a = rt.init("com/google/gson/internal/ReflectionAccessFilterHelper").and_then(|()| rt.enter(crate::m1_library_gson::c86::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l8a = s0a.take();
s0a = l4a.clone();
s1a = l8a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l9a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 118; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0a = l9a.clone();
return Ok(Value::R(s0a.clone()));
}
118 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 134; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = l10a.clone();
return Ok(Value::R(s0a.clone()));
}
134 => {
s0a = l4a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m1, &[Value::R(s0a.clone())]))?.r();
l11a = s0a.take();
s0a = l11a.clone();
if s0a.is_none() { pc = 156; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l11a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
156 => {
s0i = l2i;
if s0i != 0 { pc = 197; continue 'run; }
pc = 160; continue 'run;
}
160 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Unable to create instance of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("; Register an InstanceCreator or a TypeAdapter for this type."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l12a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
197 => {
s0a = l8a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "ALLOW", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 242; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Unable to create instance of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("; ReflectionAccessFilter does not permit using reflection or Unsafe. Register an InstanceCreator or a TypeAdapter for this type or adjust the access filter to allow using reflection."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l12a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l12a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
242 => {
s0a = l0a.clone();
s1a = l4a.clone();
s0a = rt.enter(crate::m1_library_gson::c58::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("java/util/EnumSet"));
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_library_gson::c58::m16, descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/EnumMap"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 29; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_library_gson::c58::m15, descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
29 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isAbstract", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 12; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l0a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
pc = 27; continue 'run;
}
24 => {
l3a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
27 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "ALLOW", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 59; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l2a.clone();
s1a = None;
s0i = rt.init("com/google/gson/internal/ReflectionAccessFilterHelper").and_then(|()| rt.enter(crate::m1_library_gson::c86::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "BLOCK_ALL", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 59; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "getModifiers", "()I", &[Value::R(s0a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Modifier", "isPublic", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 63; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 1i32;
pc = 64; continue 'run;
}
63 => {
s0i = 0i32;
pc = 64; continue 'run;
}
64 => {
l3i = s0i;
s0i = l3i;
if s0i != 0 { pc = 105; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Unable to invoke no-args constructor of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("; constructor is not accessible and ReflectionAccessFilter does not permit making it accessible. Register an InstanceCreator or a TypeAdapter for this type, change the visibility of the constructor or adjust the access filter."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
105 => {
s0a = l1a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "ALLOW", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 133; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m9, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 133; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
133 => {
s0a = l2a.clone();
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_library_gson::c58::m14, descriptor: "(Ljava/lang/reflect/Constructor;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 24; continue 'run; } return Err(thrown); }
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("java/util/Collection"));
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m7, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = Some(Obj::class("java/util/Map"));
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/ArrayList"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/ArrayList", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/LinkedHashSet"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 30; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/LinkedHashSet", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
30 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/TreeSet"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/TreeSet", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/ArrayDeque"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/ArrayDeque", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 26; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
26 => {
s0a = l1a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.init("com/google/gson/internal/GsonTypes").and_then(|()| rt.enter(crate::m1_library_gson::c65::m6, &[Value::R(s0a.clone())]))?.r();
s1a = Some(Obj::class("java/lang/String"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 41; continue 'run; }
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

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = Some(Obj::class("com/google/gson/internal/LinkedTreeMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/internal/ConstructorConstructor").and_then(|()| rt.enter(crate::m1_library_gson::c58::m8, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_library_gson::c58::m13, descriptor: "()Ljava/util/Map;", is_static: true }, vec![]);
return Ok(Value::R(s0a.clone()));
}
22 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/LinkedHashMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/LinkedHashMap", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
37 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/TreeMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/TreeMap", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/concurrent/ConcurrentHashMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/concurrent/ConcurrentHashMap", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
67 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/concurrent/ConcurrentSkipListMap"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Construct { owner: "java/util/concurrent/ConcurrentSkipListMap", descriptor: "()V" }, vec![]);
return Ok(Value::R(s0a.clone()));
}
82 => {
s0a = None;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/ConstructorConstructor", "useJdkUnsafe", "Z", &s0a)?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.make_lambda("com/google/gson/internal/ObjectConstructor", "construct", "()Ljava/lang/Object;", Target::Mod { code: crate::m1_library_gson::c58::m12, descriptor: "(Ljava/lang/Class;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("Unable to create instance of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("; usage of JDK Unsafe is disabled. Registering an InstanceCreator or a TypeAdapter for this type, adding a no-args constructor, or enabling usage of JDK Unsafe may fix this problem."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructors", "()[Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone())])?.r();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 67; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" Or adjust your R8 configuration to keep the no-args constructor of the class."));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 67; continue 'run;
}
67 => {
s0a = rt.new_object("com/google/gson/internal/ConstructorConstructor$ThrowingObjectConstructor")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m1_library_gson::c57::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/ConstructorConstructor", "instanceCreators", "Ljava/util/Map;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.get_static("com/google/gson/internal/UnsafeAllocator", "INSTANCE", "Lcom/google/gson/internal/UnsafeAllocator;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/internal/UnsafeAllocator", "newInstance", "(Ljava/lang/Class;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unable to create instance of "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(". Registering an InstanceCreator or a TypeAdapter for this type, or adding a no-args constructor may fix this problem."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/Exception") { s0a = Some(thrown.0); pc = 10; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/LinkedTreeMap")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c76::m0, &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed to invoke constructor '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m5, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' with no args"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
l1a = s0a.take();
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Failed to invoke constructor '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m5, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' with no args"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/reflect/InvocationTargetException", "getCause", "()Ljava/lang/Throwable;", &[Value::R(s3a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
92 => {
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m14, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 11; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 50; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 92; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 68; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 40; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.new_object("java/util/EnumMap")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Class")?;
rt.invoke(Call::Special, "java/util/EnumMap", "<init>", "(Ljava/lang/Class;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid EnumMap type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid EnumMap type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 64; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
s0a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Class"));
if s0i == 0 { pc = 36; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
s0a = rt.invoke(Call::Static, "java/util/EnumSet", "noneOf", "(Ljava/lang/Class;)Ljava/util/EnumSet;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid EnumSet type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid EnumSet type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_library_gson::c20::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/ConstructorConstructor",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;ZLjava/util/List;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<Ljava/lang/reflect/Type;Lcom/google/gson/InstanceCreator<*>;>;ZLjava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "checkInstantiable", descriptor: "(Ljava/lang/Class;)Ljava/lang/String;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/lang/Class<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/internal/ObjectConstructor;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lcom/google/gson/reflect/TypeToken;Z)Lcom/google/gson/internal/ObjectConstructor;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/reflect/TypeToken<TT;>;Z)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newSpecialCollectionConstructor", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Lcom/google/gson/internal/ObjectConstructor;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/reflect/Type;Ljava/lang/Class<-TT;>;)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newDefaultConstructor", descriptor: "(Ljava/lang/Class;Lcom/google/gson/ReflectionAccessFilter$FilterResult;)Lcom/google/gson/internal/ObjectConstructor;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<-TT;>;Lcom/google/gson/ReflectionAccessFilter$FilterResult;)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newDefaultImplementationConstructor", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Lcom/google/gson/internal/ObjectConstructor;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/reflect/Type;Ljava/lang/Class<-TT;>;)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newCollectionConstructor", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/internal/ObjectConstructor;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Class<*>;)Lcom/google/gson/internal/ObjectConstructor<+Ljava/util/Collection<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasStringKeyType", descriptor: "(Ljava/lang/reflect/Type;)Z", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newMapConstructor", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Class;)Lcom/google/gson/internal/ObjectConstructor;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Class<*>;)Lcom/google/gson/internal/ObjectConstructor<+Ljava/util/Map<*Ljava/lang/Object;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newUnsafeAllocator", descriptor: "(Ljava/lang/Class;)Lcom/google/gson/internal/ObjectConstructor;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<-TT;>;)Lcom/google/gson/internal/ObjectConstructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newUnsafeAllocator$4", descriptor: "(Ljava/lang/Class;)Ljava/lang/Object;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newMapConstructor$3", descriptor: "()Ljava/util/Map;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newDefaultConstructor$2", descriptor: "(Ljava/lang/reflect/Constructor;)Ljava/lang/Object;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newSpecialCollectionConstructor$1", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$newSpecialCollectionConstructor$0", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "instanceCreators", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<Ljava/lang/reflect/Type;Lcom/google/gson/InstanceCreator<*>;>;"), annotations: &[] } }, FieldInfo { name: "useJdkUnsafe", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "reflectionFilters", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
