#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
rt.put_field("com/google/gson/stream/JsonReader", "strictness", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 255i32;
rt.put_field("com/google/gson/stream/JsonReader", "nestingLimit", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1024i32;
s1a = rt.new_array(b'C', s1i)?;
rt.put_field("com/google/gson/stream/JsonReader", "buffer", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "limit", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 32i32;
s1a = rt.new_array(b'I', s1i)?;
rt.put_field("com/google/gson/stream/JsonReader", "stack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s2a, Value::I(s3i))?;
s2i = 6i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 32i32;
s1a = rt.new_ref_array("java/lang/String", s1i)?;
rt.put_field("com/google/gson/stream/JsonReader", "pathNames", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 32i32;
s1a = rt.new_array(b'I', s1i)?;
rt.put_field("com/google/gson/stream/JsonReader", "pathIndices", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("in == null"));
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/io/Reader")?;
rt.put_field("com/google/gson/stream/JsonReader", "in", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
if s1i == 0 { pc = 11; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
pc = 14; continue 'run;
}
11 => {
s1a = rt.get_static("com/google/gson/Strictness", "LEGACY_STRICT", "Lcom/google/gson/Strictness;")?.r();
pc = 14; continue 'run;
}
14 => {
rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "setStrictness", "(Lcom/google/gson/Strictness;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
return Ok(Value::I(s0i));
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
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/stream/JsonReader", "strictness", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 31; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid nesting limit: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/gson/stream/JsonReader", "nestingLimit", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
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
s0i = rt.get_field("com/google/gson/stream/JsonReader", "nestingLimit", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 3i32;
if s0i != s1i { pc = 44; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1i = 1i32;
rt.enter(crate::m5_library_gson::c215::m30, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 0i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 51; continue 'run;
}
44 => {
s0a = l0a.clone();
s1a = Some(rt.intern("BEGIN_ARRAY"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
51 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 4i32;
if s0i != s1i { pc = 52; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 59; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = Some(rt.intern("END_ARRAY"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
59 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 1i32;
if s0i != s1i { pc = 32; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1i = 3i32;
rt.enter(crate::m5_library_gson::c215::m30, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 39; continue 'run;
}
32 => {
s0a = l0a.clone();
s1a = Some(rt.intern("BEGIN_OBJECT"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
39 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 2i32;
if s0i != s1i { pc = 62; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 69; continue 'run;
}
62 => {
s0a = l0a.clone();
s1a = Some(rt.intern("END_OBJECT"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
69 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 2i32;
if s0i == s1i { pc = 34; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l1i;
s1i = 4i32;
if s0i == s1i { pc = 34; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l1i;
s1i = 17i32;
if s0i == s1i { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0i = 1i32;
pc = 35; continue 'run;
}
34 => {
s0i = 0i32;
pc = 35; continue 'run;
}
35 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
pc = match s0i { 1i32 => 96, 2i32 => 100, 3i32 => 104, 4i32 => 108, 5i32 => 116, 6i32 => 116, 7i32 => 120, 8i32 => 124, 9i32 => 124, 10i32 => 124, 11i32 => 124, 12i32 => 112, 13i32 => 112, 14i32 => 112, 15i32 => 128, 16i32 => 128, 17i32 => 132, _ => 136 }; continue 'run;
}
96 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BEGIN_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
100 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_OBJECT", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
104 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BEGIN_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
108 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_ARRAY", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
112 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NAME", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
116 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "BOOLEAN", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
120 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NULL", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
124 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "STRING", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
128 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "NUMBER", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
132 => {
s0a = rt.get_static("com/google/gson/stream/JsonToken", "END_DOCUMENT", "Lcom/google/gson/stream/JsonToken;")?.r();
return Ok(Value::R(s0a.clone()));
}
136 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
l1i = s0i;
s0i = l1i;
s1i = 1i32;
if s0i != s1i { pc = 32; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 2i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 540; continue 'run;
}
32 => {
s0i = l1i;
s1i = 2i32;
if s0i != s1i { pc = 107; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
pc = match s0i { 44i32 => 94, 59i32 => 90, 93i32 => 80, _ => 97 }; continue 'run;
}
80 => {
s0a = l0a.clone();
s1i = 4i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
90 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
pc = 94; continue 'run;
}
94 => {
pc = 104; continue 'run;
}
97 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated array"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
104 => {
pc = 540; continue 'run;
}
107 => {
s0i = l1i;
s1i = 3i32;
if s0i == s1i { pc = 117; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0i = l1i;
s1i = 5i32;
if s0i != s1i { pc = 329; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 4i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = l1i;
s1i = 5i32;
if s0i != s1i { pc = 200; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
pc = match s0i { 44i32 => 190, 59i32 => 186, 125i32 => 176, _ => 193 }; continue 'run;
}
176 => {
s0a = l0a.clone();
s1i = 2i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
186 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
pc = 190; continue 'run;
}
190 => {
pc = 200; continue 'run;
}
193 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated object"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
200 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
pc = match s0i { 34i32 => 240, 39i32 => 251, 125i32 => 266, _ => 288 }; continue 'run;
}
240 => {
s0a = l0a.clone();
s1i = 13i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
251 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 12i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
266 => {
s0i = l1i;
s1i = 5i32;
if s0i == s1i { pc = 281; continue 'run; }
pc = 271; continue 'run;
}
271 => {
s0a = l0a.clone();
s1i = 2i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
281 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Expected name"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
288 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
s1i = (s1i as u16) as i32;
s0i = rt.enter(crate::m5_library_gson::c215::m16, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 322; continue 'run; }
pc = 311; continue 'run;
}
311 => {
s0a = l0a.clone();
s1i = 14i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
322 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Expected name"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
329 => {
s0i = l1i;
s1i = 4i32;
if s0i != s1i { pc = 443; continue 'run; }
pc = 334; continue 'run;
}
334 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 5i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
pc = match s0i { 58i32 => 380, 61i32 => 383, _ => 433 }; continue 'run;
}
380 => {
pc = 440; continue 'run;
}
383 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i < s1i { pc = 406; continue 'run; }
pc = 398; continue 'run;
}
398 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 440; continue 'run; }
pc = 406; continue 'run;
}
406 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 62i32;
if s0i != s1i { pc = 440; continue 'run; }
pc = 420; continue 'run;
}
420 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 440; continue 'run;
}
433 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Expected ':'"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
440 => {
pc = 540; continue 'run;
}
443 => {
s0i = l1i;
s1i = 6i32;
if s0i != s1i { pc = 479; continue 'run; }
pc = 449; continue 'run;
}
449 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 463; continue 'run; }
pc = 459; continue 'run;
}
459 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m44, &[Value::R(s0a.clone())])?;
pc = 463; continue 'run;
}
463 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 7i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 540; continue 'run;
}
479 => {
s0i = l1i;
s1i = 7i32;
if s0i != s1i { pc = 524; continue 'run; }
pc = 485; continue 'run;
}
485 => {
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 507; continue 'run; }
pc = 496; continue 'run;
}
496 => {
s0a = l0a.clone();
s1i = 17i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
507 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 540; continue 'run;
}
524 => {
s0i = l1i;
s1i = 8i32;
if s0i != s1i { pc = 540; continue 'run; }
pc = 530; continue 'run;
}
530 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("JsonReader is closed"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
540 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
pc = match s0i { 34i32 => 684, 39i32 => 669, 44i32 => 627, 59i32 => 627, 91i32 => 695, 93i32 => 612, 123i32 => 705, _ => 715 }; continue 'run;
}
612 => {
s0i = l1i;
s1i = 1i32;
if s0i != s1i { pc = 627; continue 'run; }
pc = 617; continue 'run;
}
617 => {
s0a = l0a.clone();
s1i = 4i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
627 => {
s0i = l1i;
s1i = 1i32;
if s0i == s1i { pc = 637; continue 'run; }
pc = 632; continue 'run;
}
632 => {
s0i = l1i;
s1i = 2i32;
if s0i != s1i { pc = 662; continue 'run; }
pc = 637; continue 'run;
}
637 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 7i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
662 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unexpected value"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
669 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 8i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
684 => {
s0a = l0a.clone();
s1i = 9i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
695 => {
s0a = l0a.clone();
s1i = 3i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
705 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
715 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.enter(crate::m5_library_gson::c215::m14, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i == 0 { pc = 736; continue 'run; }
pc = 734; continue 'run;
}
734 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
736 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m5_library_gson::c215::m15, &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i == 0 { pc = 747; continue 'run; }
pc = 745; continue 'run;
}
745 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
747 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s1i = rt.array_load(&s1a, s2i)?.i();
s0i = rt.enter(crate::m5_library_gson::c215::m16, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 770; continue 'run; }
pc = 763; continue 'run;
}
763 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Expected value"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
770 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 10i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
l1i = s0i;
s0i = l1i;
s1i = 116i32;
if s0i == s1i { pc = 22; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = l1i;
s1i = 84i32;
if s0i != s1i { pc = 34; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = Some(rt.intern("true"));
l2a = s0a.take();
s0a = Some(rt.intern("TRUE"));
l3a = s0a.take();
s0i = 5i32;
l4i = s0i;
pc = 86; continue 'run;
}
34 => {
s0i = l1i;
s1i = 102i32;
if s0i == s1i { pc = 46; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = l1i;
s1i = 70i32;
if s0i != s1i { pc = 59; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = Some(rt.intern("false"));
l2a = s0a.take();
s0a = Some(rt.intern("FALSE"));
l3a = s0a.take();
s0i = 6i32;
l4i = s0i;
pc = 86; continue 'run;
}
59 => {
s0i = l1i;
s1i = 110i32;
if s0i == s1i { pc = 71; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = l1i;
s1i = 78i32;
if s0i != s1i { pc = 84; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = Some(rt.intern("null"));
l2a = s0a.take();
s0a = Some(rt.intern("NULL"));
l3a = s0a.take();
s0i = 7i32;
l4i = s0i;
pc = 86; continue 'run;
}
84 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
86 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "STRICT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 100; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0i = 1i32;
pc = 101; continue 'run;
}
100 => {
s0i = 0i32;
pc = 101; continue 'run;
}
101 => {
l5i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l6i = s0i;
s0i = 0i32;
l7i = s0i;
pc = 112; continue 'run;
}
112 => {
s0i = l7i;
s1i = l6i;
if s0i >= s1i { pc = 204; continue 'run; }
pc = 119; continue 'run;
}
119 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = l7i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i < s1i { pc = 146; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s0a = l0a.clone();
s1i = l7i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 146; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
146 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l7i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
l1i = s0i;
s0i = l1i;
s1a = l2a.clone();
s2i = l7i;
s1i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == s1i { pc = 184; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0i = l5i;
if s0i == 0 { pc = 188; continue 'run; }
pc = 174; continue 'run;
}
174 => {
s0i = l1i;
s1a = l3a.clone();
s2i = l7i;
s1i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i != s1i { pc = 188; continue 'run; }
pc = 184; continue 'run;
}
184 => {
s0i = 1i32;
pc = 189; continue 'run;
}
188 => {
s0i = 0i32;
pc = 189; continue 'run;
}
189 => {
l8i = s0i;
s0i = l8i;
if s0i != 0 { pc = 198; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
198 => {
l7i = l7i.wrapping_add(1i32);
pc = 112; continue 'run;
}
204 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = l6i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i < s1i { pc = 229; continue 'run; }
pc = 218; continue 'run;
}
218 => {
s0a = l0a.clone();
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 250; continue 'run; }
pc = 229; continue 'run;
}
229 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s3i = l6i;
s2i = s2i.wrapping_add(s3i);
s1i = rt.array_load(&s1a, s2i)?.i();
s0i = rt.enter(crate::m5_library_gson::c215::m16, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 250; continue 'run; }
pc = 248; continue 'run;
}
248 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
250 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l6i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10i: i32 = 0i32;
let mut l11j: i64 = 0i64;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4j: i64 = 0i64;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l3i = s0i;
s0j = 0i64;
l4j = s0j;
s0i = 0i32;
l6i = s0i;
s0i = 1i32;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
s0i = 0i32;
l9i = s0i;
pc = 30; continue 'run;
}
30 => {
s0i = l2i;
s1i = l9i;
s0i = s0i.wrapping_add(s1i);
s1i = l3i;
if s0i != s1i { pc = 71; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = l9i;
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 47; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
47 => {
s0a = l0a.clone();
s1i = l9i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 61; continue 'run; }
pc = 58; continue 'run;
}
58 => {
pc = 372; continue 'run;
}
61 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l3i = s0i;
pc = 71; continue 'run;
}
71 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l9i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
l10i = s0i;
s0i = l10i;
pc = match s0i { 43i32 => 161, 45i32 => 132, 46i32 => 196, 69i32 => 176, 101i32 => 176, _ => 210 }; continue 'run;
}
132 => {
s0i = l8i;
if s0i != 0 { pc = 146; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0i = 1i32;
l6i = s0i;
s0i = 1i32;
l8i = s0i;
pc = 366; continue 'run;
}
146 => {
s0i = l8i;
s1i = 5i32;
if s0i != s1i { pc = 159; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0i = 6i32;
l8i = s0i;
pc = 366; continue 'run;
}
159 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
161 => {
s0i = l8i;
s1i = 5i32;
if s0i != s1i { pc = 174; continue 'run; }
pc = 167; continue 'run;
}
167 => {
s0i = 6i32;
l8i = s0i;
pc = 366; continue 'run;
}
174 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
176 => {
s0i = l8i;
s1i = 2i32;
if s0i == s1i { pc = 188; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0i = l8i;
s1i = 4i32;
if s0i != s1i { pc = 194; continue 'run; }
pc = 188; continue 'run;
}
188 => {
s0i = 5i32;
l8i = s0i;
pc = 366; continue 'run;
}
194 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
196 => {
s0i = l8i;
s1i = 2i32;
if s0i != s1i { pc = 208; continue 'run; }
pc = 202; continue 'run;
}
202 => {
s0i = 3i32;
l8i = s0i;
pc = 366; continue 'run;
}
208 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
210 => {
s0i = l10i;
s1i = 48i32;
if s0i < s1i { pc = 224; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0i = l10i;
s1i = 57i32;
if s0i <= s1i { pc = 238; continue 'run; }
pc = 224; continue 'run;
}
224 => {
s0a = l0a.clone();
s1i = l10i;
s0i = rt.enter(crate::m5_library_gson::c215::m16, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 236; continue 'run; }
pc = 233; continue 'run;
}
233 => {
pc = 372; continue 'run;
}
236 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
238 => {
s0i = l8i;
s1i = 1i32;
if s0i == s1i { pc = 249; continue 'run; }
pc = 244; continue 'run;
}
244 => {
s0i = l8i;
if s0i != 0 { pc = 264; continue 'run; }
pc = 249; continue 'run;
}
249 => {
s0i = l10i;
s1i = 48i32;
s0i = s0i.wrapping_sub(s1i);
s0i = s0i.wrapping_neg();
s0j = s0i as i64;
l4j = s0j;
s0i = 2i32;
l8i = s0i;
pc = 366; continue 'run;
}
264 => {
s0i = l8i;
s1i = 2i32;
if s0i != s1i { pc = 337; continue 'run; }
pc = 270; continue 'run;
}
270 => {
s0j = l4j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 279; continue 'run; }
pc = 277; continue 'run;
}
277 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
279 => {
s0j = l4j;
s1j = 10i64;
s0j = s0j.wrapping_mul(s1j);
s1i = l10i;
s2i = 48i32;
s1i = s1i.wrapping_sub(s2i);
s1j = s1i as i64;
s0j = s0j.wrapping_sub(s1j);
l11j = s0j;
s0i = l7i;
s1j = l4j;
s2j = -922337203685477580i64;
s1i = s1j.cmp(&s2j) as i32;
if s1i > 0 { pc = 322; continue 'run; }
pc = 305; continue 'run;
}
305 => {
s1j = l4j;
s2j = -922337203685477580i64;
s1i = s1j.cmp(&s2j) as i32;
if s1i != 0 { pc = 326; continue 'run; }
pc = 314; continue 'run;
}
314 => {
s1j = l11j;
s2j = l4j;
s1i = s1j.cmp(&s2j) as i32;
if s1i >= 0 { pc = 326; continue 'run; }
pc = 322; continue 'run;
}
322 => {
s1i = 1i32;
pc = 327; continue 'run;
}
326 => {
s1i = 0i32;
pc = 327; continue 'run;
}
327 => {
s0i = s0i & s1i;
l7i = s0i;
s0j = l11j;
l4j = s0j;
pc = 366; continue 'run;
}
337 => {
s0i = l8i;
s1i = 3i32;
if s0i != s1i { pc = 349; continue 'run; }
pc = 343; continue 'run;
}
343 => {
s0i = 4i32;
l8i = s0i;
pc = 366; continue 'run;
}
349 => {
s0i = l8i;
s1i = 5i32;
if s0i == s1i { pc = 362; continue 'run; }
pc = 355; continue 'run;
}
355 => {
s0i = l8i;
s1i = 6i32;
if s0i != s1i { pc = 366; continue 'run; }
pc = 362; continue 'run;
}
362 => {
s0i = 7i32;
l8i = s0i;
pc = 366; continue 'run;
}
366 => {
l9i = l9i.wrapping_add(1i32);
pc = 30; continue 'run;
}
372 => {
s0i = l8i;
s1i = 2i32;
if s0i != s1i { pc = 448; continue 'run; }
pc = 378; continue 'run;
}
378 => {
s0i = l7i;
if s0i == 0 { pc = 448; continue 'run; }
pc = 383; continue 'run;
}
383 => {
s0j = l4j;
s1j = i64::MIN;
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 397; continue 'run; }
pc = 392; continue 'run;
}
392 => {
s0i = l6i;
if s0i == 0 { pc = 448; continue 'run; }
pc = 397; continue 'run;
}
397 => {
s0j = l4j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 409; continue 'run; }
pc = 404; continue 'run;
}
404 => {
s0i = l6i;
if s0i != 0 { pc = 448; continue 'run; }
pc = 409; continue 'run;
}
409 => {
s0a = l0a.clone();
s1i = l6i;
if s1i == 0 { pc = 420; continue 'run; }
pc = 415; continue 'run;
}
415 => {
s1j = l4j;
pc = 423; continue 'run;
}
420 => {
s1j = l4j;
s1j = s1j.wrapping_neg();
pc = 423; continue 'run;
}
423 => {
rt.put_field("com/google/gson/stream/JsonReader", "peekedLong", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l9i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 15i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
448 => {
s0i = l8i;
s1i = 2i32;
if s0i == s1i { pc = 467; continue 'run; }
pc = 454; continue 'run;
}
454 => {
s0i = l8i;
s1i = 4i32;
if s0i == s1i { pc = 467; continue 'run; }
pc = 460; continue 'run;
}
460 => {
s0i = l8i;
s1i = 7i32;
if s0i != s1i { pc = 484; continue 'run; }
pc = 467; continue 'run;
}
467 => {
s0a = l0a.clone();
s1i = l9i;
rt.put_field("com/google/gson/stream/JsonReader", "peekedNumberLength", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 16i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
484 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
pc = match s0i { 9i32 => 144, 10i32 => 144, 12i32 => 144, 13i32 => 144, 32i32 => 144, 35i32 => 140, 44i32 => 144, 47i32 => 140, 58i32 => 144, 59i32 => 140, 61i32 => 140, 91i32 => 144, 92i32 => 140, 93i32 => 144, 123i32 => 144, 125i32 => 144, _ => 146 }; continue 'run;
}
140 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
pc = 144; continue 'run;
}
144 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
146 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 14i32;
if s0i != s1i { pc = 28; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c215::m24, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 67; continue 'run;
}
28 => {
s0i = l1i;
s1i = 12i32;
if s0i != s1i { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = 39i32;
s0a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 67; continue 'run;
}
44 => {
s0i = l1i;
s1i = 13i32;
if s0i != s1i { pc = 60; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1i = 34i32;
s0a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 67; continue 'run;
}
60 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a name"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
67 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = l2a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 28; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m5_library_gson::c215::m24, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 146; continue 'run;
}
28 => {
s0i = l1i;
s1i = 8i32;
if s0i != s1i { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1i = 39i32;
s0a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 146; continue 'run;
}
44 => {
s0i = l1i;
s1i = 9i32;
if s0i != s1i { pc = 60; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
s1i = 34i32;
s0a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 146; continue 'run;
}
60 => {
s0i = l1i;
s1i = 11i32;
if s0i != s1i { pc = 79; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 146; continue 'run;
}
79 => {
s0i = l1i;
s1i = 15i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 85; continue 'run;
}
85 => {
s0a = l0a.clone();
s0j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s0a)?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "toString", "(J)Ljava/lang/String;", &[Value::J(s0j)])?.r();
l2a = s0a.take();
pc = 146; continue 'run;
}
96 => {
s0i = l1i;
s1i = 16i32;
if s0i != s1i { pc = 138; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s3a)?.i();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s4a)?.i();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 146; continue 'run;
}
138 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a string"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
146 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 5i32;
if s0i != s1i { pc = 41; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
41 => {
s0i = l1i;
s1i = 6i32;
if s0i != s1i { pc = 69; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = 0i32;
return Ok(Value::I(s0i));
}
69 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a boolean"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 7i32;
if s0i != s1i { pc = 43; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
pc = 50; continue 'run;
}
43 => {
s0a = l0a.clone();
s1a = Some(rt.intern("null"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 15i32;
if s0i != s1i { pc = 46; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s0j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s0a)?.j();
s0d = s0j as f64;
return Ok(Value::D(s0d));
}
46 => {
s0i = l1i;
s1i = 16i32;
if s0i != s1i { pc = 91; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/String")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s4a)?.i();
s5a = l0a.clone();
s5i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s5a)?.i();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 158; continue 'run;
}
91 => {
s0i = l1i;
s1i = 8i32;
if s0i == s1i { pc = 103; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0i = l1i;
s1i = 9i32;
if s0i != s1i { pc = 127; continue 'run; }
pc = 103; continue 'run;
}
103 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2i = l1i;
s3i = 8i32;
if s2i != s3i { pc = 116; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s2i = 39i32;
pc = 118; continue 'run;
}
116 => {
s2i = 34i32;
pc = 118; continue 'run;
}
118 => {
s1a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 158; continue 'run;
}
127 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 144; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m5_library_gson::c215::m24, &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 158; continue 'run;
}
144 => {
s0i = l1i;
s1i = 11i32;
if s0i == s1i { pc = 158; continue 'run; }
pc = 150; continue 'run;
}
150 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a double"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
158 => {
s0a = l0a.clone();
s1i = 11i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a)?.r();
s0d = rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 221; continue 'run; }
pc = 182; continue 'run;
}
182 => {
s0d = l2d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isNaN", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 196; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0d = l2d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isInfinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i == 0 { pc = 221; continue 'run; }
pc = 196; continue 'run;
}
196 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("JSON forbids NaN and infinities: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2d = l2d;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::D(s2d)])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
221 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0d = l2d;
return Ok(Value::D(s0d));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l2d: f64 = 0f64;
let mut l2j: i64 = 0i64;
let mut l4j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 15i32;
if s0i != s1i { pc = 45; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s0j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s0a)?.j();
return Ok(Value::J(s0j));
}
45 => {
s0i = l1i;
s1i = 16i32;
if s0i != s1i { pc = 90; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/String")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s4a)?.i();
s5a = l0a.clone();
s5i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s5a)?.i();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 196; continue 'run;
}
90 => {
s0i = l1i;
s1i = 8i32;
if s0i == s1i { pc = 108; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0i = l1i;
s1i = 9i32;
if s0i == s1i { pc = 108; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 188; continue 'run; }
pc = 108; continue 'run;
}
108 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 125; continue 'run; }
pc = 114; continue 'run;
}
114 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m5_library_gson::c215::m24, &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 146; continue 'run;
}
125 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2i = l1i;
s3i = 8i32;
if s2i != s3i { pc = 138; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s2i = 39i32;
pc = 140; continue 'run;
}
138 => {
s2i = 34i32;
pc = 140; continue 'run;
}
140 => {
s1a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 146; continue 'run;
}
146 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s1a)?.r();
rt.enter(crate::m5_library_gson::c215::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0j = match rt.invoke(Call::Static, "java/lang/Long", "parseLong", "(Ljava/lang/String;)J", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
l2j = s0j;
s0a = l0a.clone();
s1i = 0i32;
match rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1i = match rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = match rt.array_load(&s2a, s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0j = l2j;
return Ok(Value::J(s0j));
}
184 => {
l2a = s0a.take();
pc = 196; continue 'run;
}
188 => {
s0a = l0a.clone();
s1a = Some(rt.intern("a long"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
196 => {
s0a = l0a.clone();
s1i = 11i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a)?.r();
s0d = rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())])?.d();
l2d = s0d;
s0d = l2d;
s0j = s0d as i64;
l4j = s0j;
s0j = l4j;
s0d = s0j as f64;
s1d = l2d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 260; continue 'run; }
pc = 222; continue 'run;
}
222 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected a long but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
260 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0j = l4j;
return Ok(Value::J(s0j));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 184; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l5i = s0i;
s0i = l4i;
l6i = s0i;
pc = 23; continue 'run;
}
23 => {
s0i = l4i;
s1i = l5i;
if s0i >= s1i { pc = 230; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l2a.clone();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s0i = rt.array_load(&s0a, s1i)?.i();
l7i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 64; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0i = l7i;
s1i = 32i32;
if s0i >= s1i { pc = 64; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unescaped control characters (\\u0000-\\u001F) are not allowed in strict mode"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0i = l7i;
s1i = l1i;
if s0i != s1i { pc = 117; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l4i;
s1i = l6i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l8i = s0i;
s0a = l3a.clone();
if s0a.is_some() { pc = 102; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3i = l6i;
s4i = l8i;
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
102 => {
s0a = l3a.clone();
s1a = l2a.clone();
s2i = l6i;
s3i = l8i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([CII)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
117 => {
s0i = l7i;
s1i = 92i32;
if s0i != s1i { pc = 204; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l4i;
s1i = l6i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l8i = s0i;
s0a = l3a.clone();
if s0a.is_some() { pc = 166; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0i = l8i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
l9i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = l9i;
s3i = 16i32;
s2i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s2i), Value::I(s3i)])?.i();
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
pc = 166; continue 'run;
}
166 => {
s0a = l3a.clone();
s1a = l2a.clone();
s2i = l6i;
s3i = l8i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([CII)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = l3a.clone();
s1a = l0a.clone();
s1i = rt.enter(crate::m5_library_gson::c215::m41, &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l4i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l5i = s0i;
s0i = l4i;
l6i = s0i;
pc = 227; continue 'run;
}
204 => {
s0i = l7i;
s1i = 10i32;
if s0i != s1i { pc = 227; continue 'run; }
pc = 211; continue 'run;
}
211 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 227; continue 'run;
}
227 => {
pc = 23; continue 'run;
}
230 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 258; continue 'run; }
pc = 234; continue 'run;
}
234 => {
s0i = l4i;
s1i = l6i;
s0i = s0i.wrapping_sub(s1i);
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
l7i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = l7i;
s3i = 16i32;
s2i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s2i), Value::I(s3i)])?.i();
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
pc = 258; continue 'run;
}
258 => {
s0a = l3a.clone();
s1a = l2a.clone();
s2i = l6i;
s3i = l4i;
s4i = l6i;
s3i = s3i.wrapping_sub(s4i);
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([CII)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = l0a.clone();
s1i = l4i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 293; continue 'run; }
pc = 285; continue 'run;
}
285 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated string"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
293 => {
pc = 7; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i >= s1i { pc = 181; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 9i32 => 172, 10i32 => 172, 12i32 => 172, 13i32 => 172, 32i32 => 172, 35i32 => 168, 44i32 => 172, 47i32 => 168, 58i32 => 172, 59i32 => 168, 61i32 => 168, 91i32 => 172, 92i32 => 168, 93i32 => 172, 123i32 => 172, 125i32 => 172, _ => 175 }; continue 'run;
}
168 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
pc = 172; continue 'run;
}
172 => {
pc = 258; continue 'run;
}
175 => {
l2i = l2i.wrapping_add(1i32);
pc = 4; continue 'run;
}
181 => {
s0i = l2i;
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 203; continue 'run; }
pc = 190; continue 'run;
}
190 => {
s0a = l0a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 258; continue 'run; }
pc = 200; continue 'run;
}
200 => {
pc = 4; continue 'run;
}
203 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 221; continue 'run; }
pc = 207; continue 'run;
}
207 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = l2i;
s3i = 16i32;
s2i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s2i), Value::I(s3i)])?.i();
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
pc = 221; continue 'run;
}
221 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s3i = l2i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([CII)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 4; continue 'run; }
pc = 255; continue 'run;
}
255 => {
pc = 258; continue 'run;
}
258 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 281; continue 'run; }
pc = 262; continue 'run;
}
262 => {
s0a = rt.new_object("java/lang/String")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s3a)?.i();
s4i = l2i;
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 297; continue 'run;
}
281 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s3i = l2i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "([CII)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 297; continue 'run;
}
297 => {
l3a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l2a = s0a.take();
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 99; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0i = l5i;
s1i = l1i;
if s0i != s1i { pc = 42; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
42 => {
s0i = l5i;
s1i = 92i32;
if s0i != s1i { pc = 74; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.enter(crate::m5_library_gson::c215::m41, &[Value::R(s0a.clone())])?.i();
l6i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 96; continue 'run;
}
74 => {
s0i = l5i;
s1i = 10i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 96; continue 'run;
}
96 => {
pc = 16; continue 'run;
}
99 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 5; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated string"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = l1i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i >= s1i { pc = 185; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 9i32 => 168, 10i32 => 168, 12i32 => 168, 13i32 => 168, 32i32 => 168, 35i32 => 164, 44i32 => 168, 47i32 => 164, 58i32 => 168, 59i32 => 164, 61i32 => 164, 91i32 => 168, 92i32 => 164, 93i32 => 168, 123i32 => 168, 125i32 => 168, _ => 179 }; continue 'run;
}
164 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
pc = 168; continue 'run;
}
168 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
179 => {
l1i = l1i.wrapping_add(1i32);
pc = 2; continue 'run;
}
185 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 0; continue 'run; }
pc = 203; continue 'run;
}
203 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l3d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l1i = s0i;
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l1i;
s1i = 15i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s0a)?.j();
s0i = s0j as i32;
l2i = s0i;
s0a = l0a.clone();
s0j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s0a)?.j();
s1i = l2i;
s1j = s1i as i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 74; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected an int but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3j = rt.get_field("com/google/gson/stream/JsonReader", "peekedLong", "J", &s3a)?.j();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
74 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = l2i;
return Ok(Value::I(s0i));
}
96 => {
s0i = l1i;
s1i = 16i32;
if s0i != s1i { pc = 141; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/String")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s4a)?.i();
s5a = l0a.clone();
s5i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s5a)?.i();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 247; continue 'run;
}
141 => {
s0i = l1i;
s1i = 8i32;
if s0i == s1i { pc = 159; continue 'run; }
pc = 147; continue 'run;
}
147 => {
s0i = l1i;
s1i = 9i32;
if s0i == s1i { pc = 159; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 239; continue 'run; }
pc = 159; continue 'run;
}
159 => {
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 176; continue 'run; }
pc = 165; continue 'run;
}
165 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.enter(crate::m5_library_gson::c215::m24, &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 197; continue 'run;
}
176 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2i = l1i;
s3i = 8i32;
if s2i != s3i { pc = 189; continue 'run; }
pc = 184; continue 'run;
}
184 => {
s2i = 39i32;
pc = 191; continue 'run;
}
189 => {
s2i = 34i32;
pc = 191; continue 'run;
}
191 => {
s1a = rt.enter(crate::m5_library_gson::c215::m23, &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
pc = 197; continue 'run;
}
197 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s1a)?.r();
rt.enter(crate::m5_library_gson::c215::m45, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l2i = s0i;
s0a = l0a.clone();
s1i = 0i32;
match rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s1i = match rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = match rt.array_load(&s2a, s3i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = l2i;
return Ok(Value::I(s0i));
}
235 => {
l3a = s0a.take();
pc = 247; continue 'run;
}
239 => {
s0a = l0a.clone();
s1a = Some(rt.intern("an int"));
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
247 => {
s0a = l0a.clone();
s1i = 11i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s0a)?.r();
s0d = rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())])?.d();
l3d = s0d;
s0d = l3d;
s0i = s0d as i32;
l2i = s0i;
s0i = l2i;
s0d = s0i as f64;
s1d = l3d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 309; continue 'run; }
pc = 271; continue 'run;
}
271 => {
s0a = rt.new_object("java/lang/NumberFormatException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected an int but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/gson/stream/JsonReader", "peekedString", "Ljava/lang/String;", &s3a)?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NumberFormatException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
309 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/stream/JsonReader", "peekedString", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = l2i;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 235; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1i = 0i32;
s2i = 8i32;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "in", "Ljava/io/Reader;", &s0a)?.r();
rt.invoke(Call::Virtual, "java/io/Reader", "close", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
pc = 2; continue 'run;
}
2 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 16; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l2i;
pc = match s0i { 1i32 => 111, 2i32 => 138, 3i32 => 100, 4i32 => 122, 5i32 => 291, 6i32 => 291, 7i32 => 291, 8i32 => 177, 9i32 => 186, 10i32 => 170, 11i32 => 291, 12i32 => 220, 13i32 => 247, 14i32 => 195, 15i32 => 291, 16i32 => 274, 17i32 => 290, _ => 291 }; continue 'run;
}
100 => {
s0a = l0a.clone();
s1i = 1i32;
rt.enter(crate::m5_library_gson::c215::m30, &[Value::R(s0a.clone()), Value::I(s1i)])?;
l1i = l1i.wrapping_add(1i32);
pc = 291; continue 'run;
}
111 => {
s0a = l0a.clone();
s1i = 3i32;
rt.enter(crate::m5_library_gson::c215::m30, &[Value::R(s0a.clone()), Value::I(s1i)])?;
l1i = l1i.wrapping_add(1i32);
pc = 291; continue 'run;
}
122 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
l1i = l1i.wrapping_add(-1i32);
pc = 291; continue 'run;
}
138 => {
s0i = l1i;
if s0i != 0 { pc = 154; continue 'run; }
pc = 142; continue 'run;
}
142 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 154; continue 'run;
}
154 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s0a, Value::I(s1i))?;
l1i = l1i.wrapping_add(-1i32);
pc = 291; continue 'run;
}
170 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m26, &[Value::R(s0a.clone())])?;
pc = 291; continue 'run;
}
177 => {
s0a = l0a.clone();
s1i = 39i32;
rt.enter(crate::m5_library_gson::c215::m25, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 291; continue 'run;
}
186 => {
s0a = l0a.clone();
s1i = 34i32;
rt.enter(crate::m5_library_gson::c215::m25, &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 291; continue 'run;
}
195 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m26, &[Value::R(s0a.clone())])?;
s0i = l1i;
if s0i != 0 { pc = 291; continue 'run; }
pc = 203; continue 'run;
}
203 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = Some(rt.intern("<skipped>"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 291; continue 'run;
}
220 => {
s0a = l0a.clone();
s1i = 39i32;
rt.enter(crate::m5_library_gson::c215::m25, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
if s0i != 0 { pc = 291; continue 'run; }
pc = 230; continue 'run;
}
230 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = Some(rt.intern("<skipped>"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 291; continue 'run;
}
247 => {
s0a = l0a.clone();
s1i = 34i32;
rt.enter(crate::m5_library_gson::c215::m25, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = l1i;
if s0i != 0 { pc = 291; continue 'run; }
pc = 257; continue 'run;
}
257 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s2a = Some(rt.intern("<skipped>"));
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 291; continue 'run;
}
274 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "peekedNumberLength", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 291; continue 'run;
}
290 => {
return Ok(Value::Void);
}
291 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
s0i = l1i;
if s0i > 0 { pc = 2; continue 'run; }
pc = 300; continue 'run;
}
300 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
{ let t0 = s0a.clone(); let t1 = s1i; s0a = t0.clone(); s1i = t1; s2a = t0.clone(); s3i = t1; }
s2i = rt.array_load(&s2a, s3i)?.i();
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
rt.array_store(&s0a, s1i, Value::I(s2i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s0a)?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "nestingLimit", "I", &s1a)?.i();
if s0i < s1i { pc = 57; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("com/google/gson/stream/MalformedJsonException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Nesting limit "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/gson/stream/JsonReader", "nestingLimit", "I", &s3a)?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" reached"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c219::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
57 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 115; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s0a)?.i();
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
l2i = s0i;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "stack", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([II)[I", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/gson/stream/JsonReader", "pathIndices", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s1a)?.r();
s2i = l2i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/String;")?;
rt.put_field("com/google/gson/stream/JsonReader", "pathNames", &s0a, Value::R(s1a.clone()))?;
pc = 115; continue 'run;
}
115 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/stream/JsonReader", "stackSize", &s2a, Value::I(s3i))?;
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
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
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineStart", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
if s0i == s1i { pc = 59; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "limit", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2a = l2a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s4a)?.i();
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
pc = 64; continue 'run;
}
59 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "limit", &s0a, Value::I(s1i))?;
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "in", "Ljava/io/Reader;", &s0a)?.r();
s1a = l2a.clone();
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s2a)?.i();
s3a = l2a.clone();
s3i = rt.array_length(&s3a)?;
s4a = l0a.clone();
s4i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s4a)?.i();
s3i = s3i.wrapping_sub(s4i);
s0i = rt.invoke(Call::Virtual, "java/io/Reader", "read", "([CII)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.i();
s1i = s0i; 
l3i = s1i;
s1i = -1i32;
if s0i == s1i { pc = 167; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "limit", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s0a)?.i();
if s0i != 0 { pc = 157; continue 'run; }
pc = 111; continue 'run;
}
111 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "lineStart", "I", &s0a)?.i();
if s0i != 0 { pc = 157; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
if s0i <= 0 { pc = 157; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l2a.clone();
s1i = 0i32;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 65279i32;
if s0i != s1i { pc = 157; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineStart", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
l1i = l1i.wrapping_add(1i32);
pc = 157; continue 'run;
}
157 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
s1i = l1i;
if s0i < s1i { pc = 69; continue 'run; }
pc = 165; continue 'run;
}
165 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
167 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l3i;
s1i = l4i;
if s0i != s1i { pc = 49; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 35; continue 'run;
}
35 => {
pc = 320; continue 'run;
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s1i = l3i;
l3i = l3i.wrapping_add(1i32);
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0i = l5i;
s1i = 10i32;
if s0i != s1i { pc = 82; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 16; continue 'run;
}
82 => {
s0i = l5i;
s1i = 32i32;
if s0i == s1i { pc = 16; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0i = l5i;
s1i = 13i32;
if s0i == s1i { pc = 16; continue 'run; }
pc = 96; continue 'run;
}
96 => {
s0i = l5i;
s1i = 9i32;
if s0i != s1i { pc = 106; continue 'run; }
pc = 103; continue 'run;
}
103 => {
pc = 16; continue 'run;
}
106 => {
s0i = l5i;
s1i = 47i32;
if s0i != s1i { pc = 275; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l3i;
s1i = l4i;
if s0i != s1i { pc = 159; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 2i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l6i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l6i;
if s0i != 0 { pc = 159; continue 'run; }
pc = 156; continue 'run;
}
156 => {
s0i = l5i;
return Ok(Value::I(s0i));
}
159 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l2a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
l6i = s0i;
s0i = l6i;
pc = match s0i { 42i32 => 200, 47i32 => 244, _ => 272 }; continue 'run;
}
200 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = Some(rt.intern("*/"));
s0i = rt.enter(crate::m5_library_gson::c215::m35, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 228; continue 'run; }
pc = 220; continue 'run;
}
220 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated comment"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
228 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = 2i32;
s0i = s0i.wrapping_add(s1i);
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 16; continue 'run;
}
244 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m34, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 16; continue 'run;
}
272 => {
s0i = l5i;
return Ok(Value::I(s0i));
}
275 => {
s0i = l5i;
s1i = 35i32;
if s0i != s1i { pc = 309; continue 'run; }
pc = 282; continue 'run;
}
282 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m33, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c215::m34, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s0a)?.i();
l4i = s0i;
pc = 317; continue 'run;
}
309 => {
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l5i;
return Ok(Value::I(s0i));
}
317 => {
pc = 16; continue 'run;
}
320 => {
s0i = l1i;
if s0i == 0 { pc = 355; continue 'run; }
pc = 324; continue 'run;
}
324 => {
s0a = rt.new_object("java/io/EOFException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End of input"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/EOFException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
355 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "LENIENT", "Lcom/google/gson/Strictness;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Use JsonReader.setStrictness(Strictness.LENIENT) to accept malformed JSON"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
18 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i < s1i { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 75; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s2a, Value::I(s3i))?;
s0i = rt.array_load(&s0a, s1i)?.i();
l1i = s0i;
s0i = l1i;
s1i = 10i32;
if s0i != s1i { pc = 63; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 75; continue 'run;
}
63 => {
s0i = l1i;
s1i = 13i32;
if s0i != s1i { pc = 72; continue 'run; }
pc = 69; continue 'run;
}
69 => {
pc = 75; continue 'run;
}
72 => {
pc = 0; continue 'run;
}
75 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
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
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i <= s1i { pc = 26; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 113; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 10i32;
if s0i != s1i { pc = 63; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 100; continue 'run;
}
63 => {
s0i = 0i32;
l3i = s0i;
pc = 65; continue 'run;
}
65 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 98; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = l3i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1a = l1a.clone();
s2i = l3i;
s1i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == s1i { pc = 92; continue 'run; }
pc = 89; continue 'run;
}
89 => {
pc = 100; continue 'run;
}
92 => {
l3i = l3i.wrapping_add(1i32);
pc = 65; continue 'run;
}
98 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
100 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
pc = 5; continue 'run;
}
113 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s0a)?.i();
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineStart", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern(" at line "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" column "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(" path "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "getPath", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1i = 36i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
if s0i >= s1i { pc = 198; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "stack", "[I", &s0a)?.r();
s1i = l3i;
s0i = rt.array_load(&s0a, s1i)?.i();
l4i = s0i;
s0i = l4i;
pc = match s0i { 1i32 => 80, 2i32 => 80, 3i32 => 130, 4i32 => 130, 5i32 => 130, 6i32 => 160, 7i32 => 160, 8i32 => 160, _ => 163 }; continue 'run;
}
80 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathIndices", "[I", &s0a)?.r();
s1i = l3i;
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0i = l1i;
if s0i == 0 { pc = 110; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0i = l5i;
if s0i <= 0 { pc = 110; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0i = l3i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "stackSize", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 110; continue 'run; }
pc = 107; continue 'run;
}
107 => {
l5i = l5i.wrapping_add(-1i32);
pc = 110; continue 'run;
}
110 => {
s0a = l2a.clone();
s1i = 91i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 192; continue 'run;
}
130 => {
s0a = l2a.clone();
s1i = 46i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_none() { pc = 192; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/stream/JsonReader", "pathNames", "[Ljava/lang/String;", &s1a)?.r();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 192; continue 'run;
}
160 => {
pc = 192; continue 'run;
}
163 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unknown scope value: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l4i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
192 => {
l3i = l3i.wrapping_add(1i32);
pc = 15; continue 'run;
}
198 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.enter(crate::m5_library_gson::c215::m38, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0a = rt.enter(crate::m5_library_gson::c215::m38, &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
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
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i != s1i { pc = 27; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 27; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated escape sequence"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
27 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s2a, Value::I(s3i))?;
s0i = rt.array_load(&s0a, s1i)?.i();
l1i = s0i;
s0i = l1i;
pc = match s0i { 10i32 => 358, 34i32 => 412, 39i32 => 394, 47i32 => 412, 92i32 => 412, 98i32 => 346, 102i32 => 355, 110i32 => 349, 114i32 => 352, 116i32 => 343, 117i32 => 144, _ => 414 }; continue 'run;
}
144 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = 4i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i <= s1i { pc = 173; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = l0a.clone();
s1i = 4i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 173; continue 'run; }
pc = 165; continue 'run;
}
165 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Unterminated escape sequence"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
173 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l3i = s0i;
s0i = l3i;
s1i = 4i32;
s0i = s0i.wrapping_add(s1i);
l4i = s0i;
pc = 185; continue 'run;
}
185 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 330; continue 'run; }
pc = 191; continue 'run;
}
191 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
s1i = l3i;
s0i = rt.array_load(&s0a, s1i)?.i();
l5i = s0i;
s0i = l2i;
s1i = 4i32;
s0i = s0i.wrapping_shl(s1i as u32);
l2i = s0i;
s0i = l5i;
s1i = 48i32;
if s0i < s1i { pc = 228; continue 'run; }
pc = 210; continue 'run;
}
210 => {
s0i = l5i;
s1i = 57i32;
if s0i > s1i { pc = 228; continue 'run; }
pc = 217; continue 'run;
}
217 => {
s0i = l2i;
s1i = l5i;
s2i = 48i32;
s1i = s1i.wrapping_sub(s2i);
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
pc = 324; continue 'run;
}
228 => {
s0i = l5i;
s1i = 97i32;
if s0i < s1i { pc = 256; continue 'run; }
pc = 235; continue 'run;
}
235 => {
s0i = l5i;
s1i = 102i32;
if s0i > s1i { pc = 256; continue 'run; }
pc = 242; continue 'run;
}
242 => {
s0i = l2i;
s1i = l5i;
s2i = 97i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
pc = 324; continue 'run;
}
256 => {
s0i = l5i;
s1i = 65i32;
if s0i < s1i { pc = 284; continue 'run; }
pc = 263; continue 'run;
}
263 => {
s0i = l5i;
s1i = 70i32;
if s0i > s1i { pc = 284; continue 'run; }
pc = 270; continue 'run;
}
270 => {
s0i = l2i;
s1i = l5i;
s2i = 65i32;
s1i = s1i.wrapping_sub(s2i);
s2i = 10i32;
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
pc = 324; continue 'run;
}
284 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("Malformed Unicode escape \\u"));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = rt.new_object("java/lang/String")?;
s3a = s2a.clone(); 
s4a = l0a.clone();
s4a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s4a)?.r();
s5a = l0a.clone();
s5i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s5a)?.i();
s6i = 4i32;
rt.invoke(Call::Special, "java/lang/String", "<init>", "([CII)V", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::I(s6i)])?;
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
324 => {
l3i = l3i.wrapping_add(1i32);
pc = 185; continue 'run;
}
330 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0i = l2i;
s0i = (s0i as u16) as i32;
return Ok(Value::I(s0i));
}
343 => {
s0i = 9i32;
return Ok(Value::I(s0i));
}
346 => {
s0i = 8i32;
return Ok(Value::I(s0i));
}
349 => {
s0i = 10i32;
return Ok(Value::I(s0i));
}
352 => {
s0i = 13i32;
return Ok(Value::I(s0i));
}
355 => {
s0i = 12i32;
return Ok(Value::I(s0i));
}
358 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 376; continue 'run; }
pc = 368; continue 'run;
}
368 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Cannot escape a newline character in strict mode"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
376 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "lineNumber", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "lineNumber", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
rt.put_field("com/google/gson/stream/JsonReader", "lineStart", &s0a, Value::I(s1i))?;
pc = 394; continue 'run;
}
394 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "strictness", "Lcom/google/gson/Strictness;", &s0a)?.r();
s1a = rt.get_static("com/google/gson/Strictness", "STRICT", "Lcom/google/gson/Strictness;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 412; continue 'run; }
pc = 404; continue 'run;
}
404 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Invalid escaped character \"'\" in strict mode"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
412 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
414 => {
s0a = l0a.clone();
s1a = Some(rt.intern("Invalid escape sequence"));
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/stream/MalformedJsonException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("\nSee "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("malformed-json"));
s3a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m5_library_gson::c91::m1, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m5_library_gson::c219::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/google/gson/stream/JsonToken", "NULL", "Lcom/google/gson/stream/JsonToken;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = Some(rt.intern("adapter-not-null-safe"));
pc = 21; continue 'run;
}
18 => {
s0a = Some(rt.intern("unexpected-json-structure"));
pc = 21; continue 'run;
}
21 => {
l3a = s0a.take();
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" but was "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "locationString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("\nSee "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s3a = rt.init("com/google/gson/internal/TroubleshootingGuide").and_then(|()| rt.enter(crate::m5_library_gson::c91::m1, &[Value::R(s3a.clone())]))?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
s0i = rt.enter(crate::m5_library_gson::c215::m32, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l1i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
s1i = 5i32;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/stream/JsonReader", "limit", "I", &s1a)?.i();
if s0i <= s1i { pc = 38; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s1i = 5i32;
s0i = rt.enter(crate::m5_library_gson::c215::m31, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 37; continue 'run;
}
37 => {
return Ok(Value::Void);
}
38 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s0a)?.i();
l2i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/stream/JsonReader", "buffer", "[C", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1i = l2i;
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 41i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l3a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 93i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l3a.clone();
s1i = l2i;
s2i = 2i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 125i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l3a.clone();
s1i = l2i;
s2i = 3i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 39i32;
if s0i != s1i { pc = 96; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0a = l3a.clone();
s1i = l2i;
s2i = 4i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
s1i = 10i32;
if s0i == s1i { pc = 97; continue 'run; }
pc = 96; continue 'run;
}
96 => {
return Ok(Value::Void);
}
97 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/stream/JsonReader", "pos", "I", &s1a)?.i();
s2i = 5i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/stream/JsonReader", "pos", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l2i;
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 51; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 127i32;
if s0i <= s1i { pc = 45; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = Some(rt.intern("String contains non-ASCII characters: "));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.enter(crate::m5_library_gson::c215::m42, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
45 => {
l2i = l2i.wrapping_add(1i32);
pc = 2; continue 'run;
}
51 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m46(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m5_library_gson::c215::m43, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m47(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/stream/JsonReader$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c214::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/JsonReaderInternalAccess", "INSTANCE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/stream/JsonReader",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Closeable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/io/Reader;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLenient", descriptor: "(Z)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "isLenient", descriptor: "()Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setStrictness", descriptor: "(Lcom/google/gson/Strictness;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getStrictness", descriptor: "()Lcom/google/gson/Strictness;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setNestingLimit", descriptor: "(I)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getNestingLimit", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginArray", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endArray", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "beginObject", descriptor: "()V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endObject", descriptor: "()V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()Lcom/google/gson/stream/JsonToken;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doPeek", descriptor: "()I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peekKeyword", descriptor: "()I", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "peekNumber", descriptor: "()I", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isLiteral", descriptor: "(C)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextBoolean", descriptor: "()Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextNull", descriptor: "()V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextDouble", descriptor: "()D", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextLong", descriptor: "()J", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextQuotedValue", descriptor: "(C)Ljava/lang/String;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextUnquotedValue", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipQuotedValue", descriptor: "(C)V", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipUnquotedValue", descriptor: "()V", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextInt", descriptor: "()I", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "close", descriptor: "()V", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipValue", descriptor: "()V", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "push", descriptor: "(I)V", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fillBuffer", descriptor: "(I)Z", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextNonWhitespace", descriptor: "(Z)I", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkLenient", descriptor: "()V", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipToEndOfLine", descriptor: "()V", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipTo", descriptor: "(Ljava/lang/String;)Z", is_static: false, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "locationString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPath", descriptor: "(Z)Ljava/lang/String;", is_static: false, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPath", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPreviousPath", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readEscapeCharacter", descriptor: "()C", is_static: false, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "syntaxError", descriptor: "(Ljava/lang/String;)Lcom/google/gson/stream/MalformedJsonException;", is_static: false, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unexpectedTokenError", descriptor: "(Ljava/lang/String;)Ljava/lang/IllegalStateException;", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "consumeNonExecutePrefix", descriptor: "()V", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "validateAscii", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Lcom/google/gson/stream/JsonReader;Ljava/lang/String;)Ljava/lang/IllegalStateException;", is_static: true, code: Some(m46 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m47 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "MIN_INCOMPLETE_INTEGER", descriptor: "J", is_static: true, constant: Some(Constant::Long(-922337203685477580)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_NONE", descriptor: "I", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_BEGIN_OBJECT", descriptor: "I", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_END_OBJECT", descriptor: "I", is_static: true, constant: Some(Constant::Int(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_BEGIN_ARRAY", descriptor: "I", is_static: true, constant: Some(Constant::Int(3)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_END_ARRAY", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_TRUE", descriptor: "I", is_static: true, constant: Some(Constant::Int(5)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_FALSE", descriptor: "I", is_static: true, constant: Some(Constant::Int(6)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_NULL", descriptor: "I", is_static: true, constant: Some(Constant::Int(7)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_SINGLE_QUOTED", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_DOUBLE_QUOTED", descriptor: "I", is_static: true, constant: Some(Constant::Int(9)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_UNQUOTED", descriptor: "I", is_static: true, constant: Some(Constant::Int(10)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_BUFFERED", descriptor: "I", is_static: true, constant: Some(Constant::Int(11)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_SINGLE_QUOTED_NAME", descriptor: "I", is_static: true, constant: Some(Constant::Int(12)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_DOUBLE_QUOTED_NAME", descriptor: "I", is_static: true, constant: Some(Constant::Int(13)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_UNQUOTED_NAME", descriptor: "I", is_static: true, constant: Some(Constant::Int(14)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_LONG", descriptor: "I", is_static: true, constant: Some(Constant::Int(15)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_NUMBER", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PEEKED_EOF", descriptor: "I", is_static: true, constant: Some(Constant::Int(17)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_NONE", descriptor: "I", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_SIGN", descriptor: "I", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_DIGIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_DECIMAL", descriptor: "I", is_static: true, constant: Some(Constant::Int(3)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_FRACTION_DIGIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_EXP_E", descriptor: "I", is_static: true, constant: Some(Constant::Int(5)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_EXP_SIGN", descriptor: "I", is_static: true, constant: Some(Constant::Int(6)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_CHAR_EXP_DIGIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(7)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "in", descriptor: "Ljava/io/Reader;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "strictness", descriptor: "Lcom/google/gson/Strictness;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_NESTING_LIMIT", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "nestingLimit", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "BUFFER_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "buffer", descriptor: "[C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "pos", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "limit", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "lineNumber", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "lineStart", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "peeked", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "peekedLong", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "peekedNumberLength", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "peekedString", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "stack", descriptor: "[I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "stackSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "pathNames", descriptor: "[Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "pathIndices", descriptor: "[I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
