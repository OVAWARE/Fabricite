#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$9")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c189::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$9", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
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
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$12")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c158::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$12", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3d = l0d;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s3a = Some(rt.intern(" is not a valid double value as per JSON specification. To override this behavior, use GsonBuilder.serializeSpecialFloatingPointValues() method."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
41 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s0i = s0j as i32;
l2i = s0i;
s0i = l2i;
s0j = s0i as i64;
s1j = l0j;
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 37; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Too big for an int: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l0j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
37 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("com.google.gson.internal.bind.JavaTimeTypeAdapters"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l0a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Class", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 0i32;
s1a = match rt.new_ref_array("java/lang/Object", s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "com/google/gson/internal/bind/TypeAdapters$FactorySupplier") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l1a = s0a.take();
s0a = l1a.clone();
s0a = match rt.invoke(Call::Interface, "com/google/gson/internal/bind/TypeAdapters$FactorySupplier", "get", "()Lcom/google/gson/TypeAdapterFactory;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
32 => {
l0a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 32; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/LinkageError") { s0a = Some(thrown.0); pc = 32; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$30")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_gson::c178::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$31")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m5_library_gson::c179::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$32")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = l2a.clone();
rt.enter(crate::m5_library_gson::c180::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$33")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_gson::c182::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m3, &[Value::D(s0d)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s0i = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m4, &[Value::J(s0j)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c155::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$1", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CLASS", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Class"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CLASS", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CLASS_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$2")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c166::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$2", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIT_SET", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/BitSet"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIT_SET", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIT_SET_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$3")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c177::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$4")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c184::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN_AS_STRING", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/lang/Boolean", "TYPE", "Ljava/lang/Class;")?.r();
s1a = Some(Obj::class("java/lang/Boolean"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BOOLEAN_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$5")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c185::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BYTE", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/lang/Byte", "TYPE", "Ljava/lang/Class;")?.r();
s1a = Some(Obj::class("java/lang/Byte"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BYTE", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BYTE_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$6")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c186::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "SHORT", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/lang/Short", "TYPE", "Ljava/lang/Class;")?.r();
s1a = Some(Obj::class("java/lang/Short"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "SHORT", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "SHORT_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$7")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c187::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "INTEGER", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s1a = Some(Obj::class("java/lang/Integer"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "INTEGER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "INTEGER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$8")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c188::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$8", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/concurrent/atomic/AtomicInteger"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$10")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c156::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$10", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_BOOLEAN", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/concurrent/atomic/AtomicBoolean"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_BOOLEAN", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_BOOLEAN_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$11")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c157::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$11", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_ARRAY", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/concurrent/atomic/AtomicIntegerArray"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_ARRAY", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ATOMIC_INTEGER_ARRAY_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$13")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c159::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LONG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$14")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c160::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LONG_AS_STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$FloatAdapter")?;
s1a = s0a.clone(); 
s2i = 0i32;
rt.enter(crate::m5_library_gson::c192::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "FLOAT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$FloatAdapter")?;
s1a = s0a.clone(); 
s2i = 1i32;
rt.enter(crate::m5_library_gson::c192::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "FLOAT_STRICT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$DoubleAdapter")?;
s1a = s0a.clone(); 
s2i = 0i32;
rt.enter(crate::m5_library_gson::c190::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$DoubleAdapter")?;
s1a = s0a.clone(); 
s2i = 1i32;
rt.enter(crate::m5_library_gson::c190::m0, &[Value::R(s1a.clone()), Value::I(s2i)])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "DOUBLE_STRICT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$15")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c161::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CHARACTER", Value::R(s0a.clone()))?;
s0a = rt.get_static("java/lang/Character", "TYPE", "Ljava/lang/Class;")?.r();
s1a = Some(Obj::class("java/lang/Character"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CHARACTER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CHARACTER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$16")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c162::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$17")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c163::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIG_DECIMAL", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/math/BigDecimal"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIG_DECIMAL", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIG_DECIMAL_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$18")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c164::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIG_INTEGER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/math/BigInteger"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "BIG_INTEGER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "BIG_INTEGER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$19")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c165::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LAZILY_PARSED_NUMBER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("com/google/gson/internal/LazilyParsedNumber"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "LAZILY_PARSED_NUMBER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LAZILY_PARSED_NUMBER_FACTORY", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/String"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$20")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c167::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUILDER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/StringBuilder"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUILDER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUILDER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$21")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c168::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUFFER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/StringBuffer"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUFFER", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "STRING_BUFFER_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$22")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c169::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "URL", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/net/URL"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "URL", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "URL_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$23")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c170::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "URI", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/net/URI"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "URI", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "URI_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$24")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c171::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "INET_ADDRESS", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/net/InetAddress"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "INET_ADDRESS", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "INET_ADDRESS_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$25")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c172::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "UUID", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/UUID"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "UUID", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "UUID_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$26")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c173::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/TypeAdapters$26", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CURRENCY", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/Currency"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CURRENCY", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CURRENCY_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$27")?;
s1a = s0a.clone(); 
s2i = 6i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("year"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("month"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5a = Some(rt.intern("dayOfMonth"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 3i32;
s5a = Some(rt.intern("hourOfDay"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 4i32;
s5a = Some(rt.intern("minute"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 5i32;
s5a = Some(rt.intern("second"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c174::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CALENDAR", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/Calendar"));
s1a = Some(Obj::class("java/util/GregorianCalendar"));
s2a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "CALENDAR", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "CALENDAR_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/TypeAdapters$28")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c175::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LOCALE", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/util/Locale"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "LOCALE", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "LOCALE_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/internal/bind/JsonElementTypeAdapter", "ADAPTER", "Lcom/google/gson/internal/bind/JsonElementTypeAdapter;")?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "JSON_ELEMENT", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("com/google/gson/JsonElement"));
s1a = rt.get_static("com/google/gson/internal/bind/TypeAdapters", "JSON_ELEMENT", "Lcom/google/gson/TypeAdapter;")?.r();
s0a = rt.init("com/google/gson/internal/bind/TypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c194::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "JSON_ELEMENT_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/internal/bind/EnumTypeAdapter", "FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.put_static("com/google/gson/internal/bind/TypeAdapters", "ENUM_FACTORY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/TypeAdapters",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "atomicLongAdapter", descriptor: "(Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;)Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicLong;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "atomicLongArrayAdapter", descriptor: "(Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;)Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicLongArray;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "checkValidFloatingPoint", descriptor: "(D)V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toIntExact", descriptor: "(J)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "javaTimeTypeAdapterFactory", descriptor: "()Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newFactory", descriptor: "(Lcom/google/gson/reflect/TypeToken;Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<TT:Ljava/lang/Object;>(Lcom/google/gson/reflect/TypeToken<TTT;>;Lcom/google/gson/TypeAdapter<TTT;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newFactory", descriptor: "(Ljava/lang/Class;Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<TT:Ljava/lang/Object;>(Ljava/lang/Class<TTT;>;Lcom/google/gson/TypeAdapter<TTT;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newFactory", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<TT:Ljava/lang/Object;>(Ljava/lang/Class<TTT;>;Ljava/lang/Class<TTT;>;Lcom/google/gson/TypeAdapter<-TTT;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newFactoryForMultipleTypes", descriptor: "(Ljava/lang/Class;Ljava/lang/Class;Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<TT:Ljava/lang/Object;>(Ljava/lang/Class<TTT;>;Ljava/lang/Class<+TTT;>;Lcom/google/gson/TypeAdapter<-TTT;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "newTypeHierarchyFactory", descriptor: "(Ljava/lang/Class;Lcom/google/gson/TypeAdapter;)Lcom/google/gson/TypeAdapterFactory;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T1:Ljava/lang/Object;>(Ljava/lang/Class<TT1;>;Lcom/google/gson/TypeAdapter<TT1;>;)Lcom/google/gson/TypeAdapterFactory;"), annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(D)V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(J)I", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CLASS", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Class;>;"), annotations: &[] } }, FieldInfo { name: "CLASS_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BIT_SET", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/BitSet;>;"), annotations: &[] } }, FieldInfo { name: "BIT_SET_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BOOLEAN", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Boolean;>;"), annotations: &[] } }, FieldInfo { name: "BOOLEAN_AS_STRING", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Boolean;>;"), annotations: &[] } }, FieldInfo { name: "BOOLEAN_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BYTE", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "BYTE_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SHORT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "SHORT_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INTEGER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "INTEGER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ATOMIC_INTEGER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicInteger;>;"), annotations: &[] } }, FieldInfo { name: "ATOMIC_INTEGER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ATOMIC_BOOLEAN", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicBoolean;>;"), annotations: &[] } }, FieldInfo { name: "ATOMIC_BOOLEAN_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ATOMIC_INTEGER_ARRAY", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/concurrent/atomic/AtomicIntegerArray;>;"), annotations: &[] } }, FieldInfo { name: "ATOMIC_INTEGER_ARRAY_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LONG", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "LONG_AS_STRING", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "FLOAT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "FLOAT_STRICT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "DOUBLE", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "DOUBLE_STRICT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Number;>;"), annotations: &[] } }, FieldInfo { name: "CHARACTER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/Character;>;"), annotations: &[] } }, FieldInfo { name: "CHARACTER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "STRING", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "BIG_DECIMAL", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/math/BigDecimal;>;"), annotations: &[] } }, FieldInfo { name: "BIG_DECIMAL_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "BIG_INTEGER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/math/BigInteger;>;"), annotations: &[] } }, FieldInfo { name: "BIG_INTEGER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LAZILY_PARSED_NUMBER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Lcom/google/gson/internal/LazilyParsedNumber;>;"), annotations: &[] } }, FieldInfo { name: "LAZILY_PARSED_NUMBER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "STRING_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "STRING_BUILDER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/StringBuilder;>;"), annotations: &[] } }, FieldInfo { name: "STRING_BUILDER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "STRING_BUFFER", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/lang/StringBuffer;>;"), annotations: &[] } }, FieldInfo { name: "STRING_BUFFER_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "URL", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/net/URL;>;"), annotations: &[] } }, FieldInfo { name: "URL_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "URI", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/net/URI;>;"), annotations: &[] } }, FieldInfo { name: "URI_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INET_ADDRESS", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/net/InetAddress;>;"), annotations: &[] } }, FieldInfo { name: "INET_ADDRESS_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "UUID", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/UUID;>;"), annotations: &[] } }, FieldInfo { name: "UUID_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CURRENCY", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/Currency;>;"), annotations: &[] } }, FieldInfo { name: "CURRENCY_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CALENDAR", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/Calendar;>;"), annotations: &[] } }, FieldInfo { name: "CALENDAR_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LOCALE", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/util/Locale;>;"), annotations: &[] } }, FieldInfo { name: "LOCALE_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "JSON_ELEMENT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Lcom/google/gson/JsonElement;>;"), annotations: &[] } }, FieldInfo { name: "JSON_ELEMENT_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ENUM_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
