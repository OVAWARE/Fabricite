#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c19::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/JsonPrimitive", "value", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c19::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/JsonPrimitive", "value", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c19::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/JsonPrimitive", "value", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c19::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Character")?;
s1a = rt.invoke(Call::Virtual, "java/lang/Character", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/JsonPrimitive", "value", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Boolean"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isBoolean", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
18 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Boolean", "parseBoolean", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 43; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("com/google/gson/internal/LazilyParsedNumber")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s2a)?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
rt.enter(crate::m5_library_gson::c68::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
43 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Primitive is neither a number nor a string"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/String"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
33 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isBoolean", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 51; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Boolean")?;
s0a = rt.invoke(Call::Virtual, "java/lang/Boolean", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
51 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unexpected value type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s3a)?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0d = rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())])?.d();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigDecimal"));
if s0i == 0 { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/math/BigDecimal")?;
pc = 27; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/gson/internal/NumberLimits").and_then(|()| rt.enter(crate::m5_library_gson::c78::m2, &[Value::R(s0a.clone())]))?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigInteger"));
if s0i == 0 { pc = 20; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/math/BigInteger")?;
pc = 47; continue 'run;
}
20 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/JsonPrimitive").and_then(|()| rt.enter(crate::m5_library_gson::c25::m22, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/math/BigInteger", "valueOf", "(J)Ljava/math/BigInteger;", &[Value::J(s0j)])?.r();
pc = 47; continue 'run;
}
40 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/gson/internal/NumberLimits").and_then(|()| rt.enter(crate::m5_library_gson::c78::m3, &[Value::R(s0a.clone())]))?.r();
pc = 47; continue 'run;
}
47 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0f = rt.invoke(Call::Virtual, "java/lang/Number", "floatValue", "()F", &[Value::R(s0a.clone())])?.f();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0f = rt.invoke(Call::Static, "java/lang/Float", "parseFloat", "(Ljava/lang/String;)F", &[Value::R(s0a.clone())])?.f();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0j = rt.invoke(Call::Static, "java/lang/Long", "parseLong", "(Ljava/lang/String;)J", &[Value::R(s0a.clone())])?.j();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Number", "shortValue", "()S", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Short", "parseShort", "(Ljava/lang/String;)S", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Number", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "isNumber", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Number", "byteValue", "()B", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Byte", "parseByte", "(Ljava/lang/String;)B", &[Value::R(s0a.clone())])?.i();
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("String value is empty"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
22 => {
s0a = l1a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 10; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 31i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/JsonPrimitive").and_then(|()| rt.enter(crate::m5_library_gson::c25::m22, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 33; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s1j = l1j;
s2i = 32i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
33 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 62; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0j = rt.invoke(Call::Static, "java/lang/Double", "doubleToLongBits", "(D)J", &[Value::D(s0d)])?.j();
l1j = s0j;
s0j = l1j;
s1j = l1j;
s2i = 32i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
62 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3d: f64 = 0f64;
let mut l5d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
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
s0a = l1a.clone();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 24; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
24 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/JsonPrimitive")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 49; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 47; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 1i32;
pc = 48; continue 'run;
}
47 => {
s0i = 0i32;
pc = 48; continue 'run;
}
48 => {
return Ok(Value::I(s0i));
}
49 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/JsonPrimitive").and_then(|()| rt.enter(crate::m5_library_gson::c25::m22, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 121; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l2a.clone();
s0i = rt.init("com/google/gson/JsonPrimitive").and_then(|()| rt.enter(crate::m5_library_gson::c25::m22, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 121; continue 'run; }
pc = 63; continue 'run;
}
63 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigInteger"));
if s0i != 0 { pc = 83; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigInteger"));
if s0i == 0 { pc = 97; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsBigInteger", "()Ljava/math/BigInteger;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsBigInteger", "()Ljava/math/BigInteger;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/math/BigInteger", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 120; continue 'run;
}
97 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s0a.clone())])?.r();
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsNumber", "()Ljava/lang/Number;", &[Value::R(s1a.clone())])?.r();
s1j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 119; continue 'run; }
pc = 115; continue 'run;
}
115 => {
s0i = 1i32;
pc = 120; continue 'run;
}
119 => {
s0i = 0i32;
pc = 120; continue 'run;
}
120 => {
return Ok(Value::I(s0i));
}
121 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 220; continue 'run; }
pc = 131; continue 'run;
}
131 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 220; continue 'run; }
pc = 141; continue 'run;
}
141 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigDecimal"));
if s0i == 0 { pc = 181; continue 'run; }
pc = 151; continue 'run;
}
151 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigDecimal"));
if s0i == 0 { pc = 181; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsBigDecimal", "()Ljava/math/BigDecimal;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsBigDecimal", "()Ljava/math/BigDecimal;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/math/BigDecimal", "compareTo", "(Ljava/math/BigDecimal;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 179; continue 'run; }
pc = 175; continue 'run;
}
175 => {
s0i = 1i32;
pc = 180; continue 'run;
}
179 => {
s0i = 0i32;
pc = 180; continue 'run;
}
180 => {
return Ok(Value::I(s0i));
}
181 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsDouble", "()D", &[Value::R(s0a.clone())])?.d();
l3d = s0d;
s0a = l2a.clone();
s0d = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "getAsDouble", "()D", &[Value::R(s0a.clone())])?.d();
l5d = s0d;
s0d = l3d;
s1d = l5d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 214; continue 'run; }
pc = 199; continue 'run;
}
199 => {
s0d = l3d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 218; continue 'run; }
pc = 206; continue 'run;
}
206 => {
s0d = l5d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 218; continue 'run; }
pc = 214; continue 'run;
}
214 => {
s0i = 1i32;
pc = 219; continue 'run;
}
218 => {
s0i = 0i32;
pc = 219; continue 'run;
}
219 => {
return Ok(Value::I(s0i));
}
220 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 59; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/JsonPrimitive", "value", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/math/BigInteger"));
if s0i != 0 { pc = 53; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Long"));
if s0i != 0 { pc = 53; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Integer"));
if s0i != 0 { pc = 53; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Short"));
if s0i != 0 { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Byte"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0i = 1i32;
pc = 58; continue 'run;
}
57 => {
s0i = 0i32;
pc = 58; continue 'run;
}
58 => {
return Ok(Value::I(s0i));
}
59 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/JsonPrimitive", "deepCopy", "()Lcom/google/gson/JsonPrimitive;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/JsonPrimitive",
    super_name: "com/google/gson/JsonElement",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Boolean;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Number;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Character;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deepCopy", descriptor: "()Lcom/google/gson/JsonPrimitive;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isBoolean", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsBoolean", descriptor: "()Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNumber", descriptor: "()Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsNumber", descriptor: "()Ljava/lang/Number;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isString", descriptor: "()Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsDouble", descriptor: "()D", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsBigDecimal", descriptor: "()Ljava/math/BigDecimal;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsBigInteger", descriptor: "()Ljava/math/BigInteger;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsFloat", descriptor: "()F", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsLong", descriptor: "()J", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsShort", descriptor: "()S", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsInt", descriptor: "()I", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsByte", descriptor: "()B", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getAsCharacter", descriptor: "()C", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isIntegral", descriptor: "(Lcom/google/gson/JsonPrimitive;)Z", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deepCopy", descriptor: "()Lcom/google/gson/JsonElement;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
