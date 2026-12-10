#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "$VALUES", "[Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5i = args.get(5).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "prefix", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "powerOf", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "power", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
s1j = s1i as i64;
s1a = rt.invoke(Call::Static, "java/math/BigInteger", "valueOf", "(J)Ljava/math/BigInteger;", &[Value::J(s1j)])?.r();
s2i = l5i;
s1a = rt.invoke(Call::Virtual, "java/math/BigInteger", "pow", "(I)Ljava/math/BigInteger;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "bytes", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l0a = s0a.take();
s0a = rt.init("com/typesafe/config/impl/SimpleConfig$MemoryUnit").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c141::m0, &[]))?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
pc = 17; continue 'run;
}
17 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 351; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l4a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "prefix", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("byte"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l4a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "prefix", "Ljava/lang/String;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("bytes"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "prefix", "Ljava/lang/String;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 138; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l0a.clone();
s1a = Some(rt.intern("b"));
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern("B"));
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = Some(rt.intern(""));
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 345; continue 'run;
}
138 => {
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "prefix", "Ljava/lang/String;", &s0a)?.r();
s1i = 0i32;
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0a = l4a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "powerOf", "I", &s0a)?.i();
s1i = 1024i32;
if s0i != s1i { pc = 251; continue 'run; }
pc = 168; continue 'run;
}
168 => {
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = l6a.clone();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("i"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("iB"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 345; continue 'run;
}
251 => {
s0a = l4a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "powerOf", "I", &s0a)?.i();
s1i = 1000i32;
if s0i != s1i { pc = 335; continue 'run; }
pc = 262; continue 'run;
}
262 => {
s0a = l4a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "power", "I", &s0a)?.i();
s1i = 1i32;
if s0i != s1i { pc = 303; continue 'run; }
pc = 271; continue 'run;
}
271 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("B"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 345; continue 'run;
}
303 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("B"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 345; continue 'run;
}
335 => {
s0a = rt.new_object("java/lang/RuntimeException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("broken MemoryUnit enum"));
rt.invoke(Call::Special, "java/lang/RuntimeException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
345 => {
l3i = l3i.wrapping_add(1i32);
pc = 17; continue 'run;
}
351 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "unitsMap", "Ljava/util/Map;")?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("BYTES"));
s3i = 0i32;
s4a = Some(rt.intern(""));
s5i = 1024i32;
s6i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "BYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("KILOBYTES"));
s3i = 1i32;
s4a = Some(rt.intern("kilo"));
s5i = 1000i32;
s6i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "KILOBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("MEGABYTES"));
s3i = 2i32;
s4a = Some(rt.intern("mega"));
s5i = 1000i32;
s6i = 2i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "MEGABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("GIGABYTES"));
s3i = 3i32;
s4a = Some(rt.intern("giga"));
s5i = 1000i32;
s6i = 3i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "GIGABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("TERABYTES"));
s3i = 4i32;
s4a = Some(rt.intern("tera"));
s5i = 1000i32;
s6i = 4i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "TERABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("PETABYTES"));
s3i = 5i32;
s4a = Some(rt.intern("peta"));
s5i = 1000i32;
s6i = 5i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "PETABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("EXABYTES"));
s3i = 6i32;
s4a = Some(rt.intern("exa"));
s5i = 1000i32;
s6i = 6i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "EXABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ZETTABYTES"));
s3i = 7i32;
s4a = Some(rt.intern("zetta"));
s5i = 1000i32;
s6i = 7i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "ZETTABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("YOTTABYTES"));
s3i = 8i32;
s4a = Some(rt.intern("yotta"));
s5i = 1000i32;
s6i = 8i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "YOTTABYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("KIBIBYTES"));
s3i = 9i32;
s4a = Some(rt.intern("kibi"));
s5i = 1024i32;
s6i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "KIBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("MEBIBYTES"));
s3i = 10i32;
s4a = Some(rt.intern("mebi"));
s5i = 1024i32;
s6i = 2i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "MEBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("GIBIBYTES"));
s3i = 11i32;
s4a = Some(rt.intern("gibi"));
s5i = 1024i32;
s6i = 3i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "GIBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("TEBIBYTES"));
s3i = 12i32;
s4a = Some(rt.intern("tebi"));
s5i = 1024i32;
s6i = 4i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "TEBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("PEBIBYTES"));
s3i = 13i32;
s4a = Some(rt.intern("pebi"));
s5i = 1024i32;
s6i = 5i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "PEBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("EXBIBYTES"));
s3i = 14i32;
s4a = Some(rt.intern("exbi"));
s5i = 1024i32;
s6i = 6i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "EXBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ZEBIBYTES"));
s3i = 15i32;
s4a = Some(rt.intern("zebi"));
s5i = 1024i32;
s6i = 7i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "ZEBIBYTES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfig$MemoryUnit")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("YOBIBYTES"));
s3i = 16i32;
s4a = Some(rt.intern("yobi"));
s5i = 1024i32;
s6i = 8i32;
rt.enter(crate::m0_com_typesafe_config::c141::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "YOBIBYTES", Value::R(s0a.clone()))?;
s0i = 17i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/SimpleConfig$MemoryUnit", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "BYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "KILOBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "MEGABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "GIGABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "TERABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "PETABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "EXABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "ZETTABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "YOTTABYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "KIBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "MEBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "GIBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "TEBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "PEBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "EXBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "ZEBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3a = rt.get_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "YOBIBYTES", "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "$VALUES", Value::R(s0a.clone()))?;
s0a = rt.init("com/typesafe/config/impl/SimpleConfig$MemoryUnit").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c141::m3, &[]))?.r();
rt.put_static("com/typesafe/config/impl/SimpleConfig$MemoryUnit", "unitsMap", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SimpleConfig$MemoryUnit",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILjava/lang/String;II)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Ljava/lang/String;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "makeUnitsMap", descriptor: "()Ljava/util/Map;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("()Ljava/util/Map<Ljava/lang/String;Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "parseUnit", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "KILOBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "MEGABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "GIGABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "TERABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "PETABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "EXABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ZETTABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "YOTTABYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "KIBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "MEBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "GIBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "TEBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "PEBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "EXBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "ZEBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "YOBIBYTES", descriptor: "Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "prefix", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "powerOf", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "power", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "bytes", descriptor: "Ljava/math/BigInteger;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "unitsMap", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0xa, signature: Some("Ljava/util/Map<Ljava/lang/String;Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;>;"), annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/impl/SimpleConfig$MemoryUnit;>;"), annotations: &[] },
    record: &[],
};
