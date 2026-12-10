#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "JAVA_TIME_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/LocalDate"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/LocalTime"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$5")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m5_library_gson::c117::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$5", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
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
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m2, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/ZoneOffset"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$7")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m5_library_gson::c119::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$7", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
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
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/LocalTime"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/ZoneOffset"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$8")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(crate::m5_library_gson::c120::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$8", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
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
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m2, &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/ZoneOffset"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = Some(Obj::class("java/time/ZoneId"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$13")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
rt.enter(crate::m5_library_gson::c112::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$13", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 43; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Missing "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" field; at path "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l2a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getPreviousPath", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c29::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
43 => {
s0a = l0a.clone();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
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
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "DURATION", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "INSTANT", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "LOCAL_DATE", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "MONTH_DAY", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m3, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "PERIOD", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "YEAR", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "YEAR_MONTH", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "ZONE_ID", "Lcom/google/gson/TypeAdapter;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m5_library_gson::c122::m5, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$1")?;
s1a = s0a.clone(); 
s2i = 2i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("seconds"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("nanos"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c108::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "DURATION", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$2")?;
s1a = s0a.clone(); 
s2i = 2i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("seconds"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("nanos"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c114::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "INSTANT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$3")?;
s1a = s0a.clone(); 
s2i = 3i32;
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
s5a = Some(rt.intern("day"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c115::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "LOCAL_DATE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$4")?;
s1a = s0a.clone(); 
s2i = 4i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("hour"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("minute"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5a = Some(rt.intern("second"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 3i32;
s5a = Some(rt.intern("nano"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c116::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "LOCAL_TIME", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$6")?;
s1a = s0a.clone(); 
s2i = 2i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("month"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("day"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c118::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "MONTH_DAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$9")?;
s1a = s0a.clone(); 
s2i = 3i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("years"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("months"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 2i32;
s5a = Some(rt.intern("days"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c121::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "PERIOD", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$10")?;
s1a = s0a.clone(); 
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("year"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c109::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "YEAR", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$11")?;
s1a = s0a.clone(); 
s2i = 2i32;
s2a = rt.new_ref_array("java/lang/String", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(rt.intern("year"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s3a = s2a.clone(); 
s4i = 1i32;
s5a = Some(rt.intern("month"));
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
rt.enter(crate::m5_library_gson::c110::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "YEAR_MONTH", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$12")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c111::m0, &[Value::R(s1a.clone())])?;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JavaTimeTypeAdapters$12", "nullSafe", "()Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "ZONE_ID", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/bind/JavaTimeTypeAdapters$14")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c113::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "JAVA_TIME_FACTORY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JavaTimeTypeAdapters",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/internal/bind/TypeAdapters$FactorySupplier"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Lcom/google/gson/TypeAdapterFactory;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "localDateTime", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter<Ljava/time/LocalDateTime;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "offsetDateTime", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter<Ljava/time/OffsetDateTime;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "offsetTime", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter<Ljava/time/OffsetTime;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "zonedDateTime", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter<Ljava/time/ZonedDateTime;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "requireNonNullField", descriptor: "(Ljava/lang/Object;Ljava/lang/String;Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(TT;Ljava/lang/String;Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/lang/Object;Ljava/lang/String;Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$500", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$600", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$700", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$800", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$900", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$1000", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$1100", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$1200", descriptor: "(Lcom/google/gson/Gson;)Lcom/google/gson/TypeAdapter;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DURATION", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/Duration;>;"), annotations: &[] } }, FieldInfo { name: "INSTANT", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/Instant;>;"), annotations: &[] } }, FieldInfo { name: "LOCAL_DATE", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/LocalDate;>;"), annotations: &[] } }, FieldInfo { name: "LOCAL_TIME", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/LocalTime;>;"), annotations: &[] } }, FieldInfo { name: "MONTH_DAY", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/MonthDay;>;"), annotations: &[] } }, FieldInfo { name: "PERIOD", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/Period;>;"), annotations: &[] } }, FieldInfo { name: "YEAR", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/Year;>;"), annotations: &[] } }, FieldInfo { name: "YEAR_MONTH", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/YearMonth;>;"), annotations: &[] } }, FieldInfo { name: "ZONE_ID", descriptor: "Lcom/google/gson/TypeAdapter;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lcom/google/gson/TypeAdapter<Ljava/time/ZoneId;>;"), annotations: &[] } }, FieldInfo { name: "JAVA_TIME_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/gson/internal/bind/IgnoreJRERequirement;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
