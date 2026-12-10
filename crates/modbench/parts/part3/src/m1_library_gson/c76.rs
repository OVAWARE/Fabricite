#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", "Ljava/util/Comparator;")?.r();
s2i = 1i32;
rt.enter(crate::m1_library_gson::c76::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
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
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", "Ljava/util/Comparator;")?.r();
s2i = l1i;
rt.enter(crate::m1_library_gson::c76::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/util/AbstractMap", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "modCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
if s1a.is_none() { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s1a = l1a.clone();
pc = 26; continue 'run;
}
23 => {
s1a = rt.get_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", "Ljava/util/Comparator;")?.r();
pc = 26; continue 'run;
}
26 => {
rt.put_field("com/google/gson/internal/LinkedTreeMap", "comparator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "allowNullValues", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/LinkedTreeMap$Node")?;
s2a = s1a.clone(); 
s3i = l2i;
rt.enter(crate::m1_library_gson::c75::m0, &[Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "header", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "findByObject", "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
pc = 18; continue 'run;
}
17 => {
s0a = None;
pc = 18; continue 'run;
}
18 => {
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "findByObject", "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
if s0a.is_none() { pc = 12; continue 'run; }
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
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("key == null"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 35; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "allowNullValues", "Z", &s0a)?.i();
if s0i != 0 { pc = 35; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("value == null"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
35 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "find", "(Ljava/lang/Object;Z)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
l4a = s0a.take();
s0a = l3a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "value", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "root", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/gson/internal/LinkedTreeMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap", "modCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "header", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = l1a.clone();
s2a = l1a.clone();
s3a = s2a.clone(); s2a = s1a.clone(); s1a = s3a.clone(); 
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", &s2a, Value::R(s3a.clone()))?;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "next", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "removeInternalByKey", "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
pc = 18; continue 'run;
}
17 => {
s0a = None;
pc = 18; continue 'run;
}
18 => {
return Ok(Value::R(s0a.clone()));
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
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "root", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
s0a = l4a.clone();
if s0a.is_none() { pc = 113; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", "Ljava/util/Comparator;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
pc = 34; continue 'run;
}
33 => {
s0a = None;
pc = 34; continue 'run;
}
34 => {
l6a = s0a.take();
pc = 36; continue 'run;
}
36 => {
s0a = l6a.clone();
if s0a.is_none() { pc = 56; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l6a.clone();
s1a = l4a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 68; continue 'run;
}
56 => {
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l4a.clone();
s2a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s2a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
pc = 68; continue 'run;
}
68 => {
l5i = s0i;
s0i = l5i;
if s0i != 0 { pc = 78; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
78 => {
s0i = l5i;
if s0i >= 0 { pc = 91; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
pc = 96; continue 'run;
}
91 => {
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
pc = 96; continue 'run;
}
96 => {
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_some() { pc = 106; continue 'run; }
pc = 103; continue 'run;
}
103 => {
pc = 113; continue 'run;
}
106 => {
s0a = l7a.clone();
l4a = s0a.take();
pc = 36; continue 'run;
}
113 => {
s0i = l2i;
if s0i != 0 { pc = 119; continue 'run; }
pc = 117; continue 'run;
}
117 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
119 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "header", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l6a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 209; continue 'run; }
pc = 130; continue 'run;
}
130 => {
s0a = l3a.clone();
s1a = rt.get_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", "Ljava/util/Comparator;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 177; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Comparable"));
if s0i != 0 { pc = 177; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0a = rt.new_object("java/lang/ClassCastException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" is not Comparable"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/ClassCastException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
177 => {
s0a = rt.new_object("com/google/gson/internal/LinkedTreeMap$Node")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "allowNullValues", "Z", &s2a)?.i();
s3a = l4a.clone();
s4a = l1a.clone();
s5a = l6a.clone();
s6a = l6a.clone();
s6a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s6a)?.r();
rt.enter(crate::m1_library_gson::c75::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
l7a = s0a.take();
s0a = l0a.clone();
s1a = l7a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap", "root", &s0a, Value::R(s1a.clone()))?;
pc = 261; continue 'run;
}
209 => {
s0a = rt.new_object("com/google/gson/internal/LinkedTreeMap$Node")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "allowNullValues", "Z", &s2a)?.i();
s3a = l4a.clone();
s4a = l1a.clone();
s5a = l6a.clone();
s6a = l6a.clone();
s6a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s6a)?.r();
rt.enter(crate::m1_library_gson::c75::m1, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
l7a = s0a.take();
s0i = l5i;
if s0i >= 0 { pc = 247; continue 'run; }
pc = 237; continue 'run;
}
237 => {
s0a = l4a.clone();
s1a = l7a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
pc = 254; continue 'run;
}
247 => {
s0a = l4a.clone();
s1a = l7a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
pc = 254; continue 'run;
}
254 => {
s0a = l0a.clone();
s1a = l4a.clone();
s2i = 1i32;
rt.enter(crate::m1_library_gson::c76::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
pc = 261; continue 'run;
}
261 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap", "modCount", &s0a, Value::I(s1i))?;
s0a = l7a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s0a = match rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "find", "(Ljava/lang/Object;Z)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 14; continue 'run;
}
13 => {
s0a = None;
pc = 14; continue 'run;
}
14 => {
return Ok(Value::R(s0a.clone()));
}
15 => {
l2a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 15; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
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
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "findByObject", "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 35; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/gson/internal/LinkedTreeMap").and_then(|()| rt.enter(crate::m1_library_gson::c76::m12, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0i = 1i32;
pc = 36; continue 'run;
}
35 => {
s0i = 0i32;
pc = 36; continue 'run;
}
36 => {
l3i = s0i;
s0i = l3i;
if s0i == 0 { pc = 45; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
pc = 46; continue 'run;
}
45 => {
s0a = None;
pc = 46; continue 'run;
}
46 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i == 0 { pc = 26; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", &s0a, Value::R(s1a.clone()))?;
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l5a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 182; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 182; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l3a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
s1a = l4a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s1a)?.i();
if s0i <= s1i { pc = 71; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap$Node", "last", "()Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone())])?.r();
pc = 76; continue 'run;
}
71 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap$Node", "first", "()Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone())])?.r();
pc = 76; continue 'run;
}
76 => {
l6a = s0a.take();
s0a = l0a.clone();
s1a = l6a.clone();
s2i = 0i32;
rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "removeInternal", "(Lcom/google/gson/internal/LinkedTreeMap$Node;Z)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0i = 0i32;
l7i = s0i;
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 120; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s0a = l3a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
l7i = s0i;
s0a = l6a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
s1a = l6a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
pc = 120; continue 'run;
}
120 => {
s0i = 0i32;
l8i = s0i;
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 160; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = l4a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
l8i = s0i;
s0a = l6a.clone();
s1a = l4a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s1a = l6a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
pc = 160; continue 'run;
}
160 => {
s0a = l6a.clone();
s1i = l7i;
s2i = l8i;
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l6a.clone();
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
182 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 200; continue 'run; }
pc = 186; continue 'run;
}
186 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
pc = 226; continue 'run;
}
200 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 220; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l4a.clone();
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
pc = 226; continue 'run;
}
220 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = None;
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 226; continue 'run;
}
226 => {
s0a = l0a.clone();
s1a = l5a.clone();
s2i = 0i32;
rt.enter(crate::m1_library_gson::c76::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap", "modCount", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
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
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "findByObject", "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 16; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = 1i32;
rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "removeInternal", "(Lcom/google/gson/internal/LinkedTreeMap$Node;Z)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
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
let mut l3a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
s0a = l1a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
if s0a.is_none() { pc = 19; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l2a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
pc = 19; continue 'run;
}
19 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 69; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
s1a = l1a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 39; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l3a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
39 => {
s0i = rt.get_static("com/google/gson/internal/LinkedTreeMap", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 61; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
s1a = l1a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 61; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
61 => {
s0a = l3a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
69 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap", "root", &s0a, Value::R(s1a.clone()))?;
pc = 74; continue 'run;
}
74 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11i: i32 = 0i32;
let mut l12i: i32 = 0i32;
let mut l13i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
l3a = s0a.take();
pc = 2; continue 'run;
}
2 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 378; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l5a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l4a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 32; continue 'run;
}
31 => {
s0i = 0i32;
pc = 32; continue 'run;
}
32 => {
l6i = s0i;
s0a = l5a.clone();
if s0a.is_none() { pc = 47; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l5a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 48; continue 'run;
}
47 => {
s0i = 0i32;
pc = 48; continue 'run;
}
48 => {
l7i = s0i;
s0i = l6i;
s1i = l7i;
s0i = s0i.wrapping_sub(s1i);
l8i = s0i;
s0i = l8i;
s1i = -2i32;
if s0i != s1i { pc = 181; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l5a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l9a = s0a.take();
s0a = l5a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 91; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l10a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 92; continue 'run;
}
91 => {
s0i = 0i32;
pc = 92; continue 'run;
}
92 => {
l11i = s0i;
s0a = l9a.clone();
if s0a.is_none() { pc = 107; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = l9a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 108; continue 'run;
}
107 => {
s0i = 0i32;
pc = 108; continue 'run;
}
108 => {
l12i = s0i;
s0i = l12i;
s1i = l11i;
s0i = s0i.wrapping_sub(s1i);
l13i = s0i;
s0i = l13i;
s1i = -1i32;
if s0i == s1i { pc = 132; continue 'run; }
pc = 123; continue 'run;
}
123 => {
s0i = l13i;
if s0i != 0 { pc = 140; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0i = l2i;
if s0i != 0 { pc = 140; continue 'run; }
pc = 132; continue 'run;
}
132 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 171; continue 'run;
}
140 => {
s0i = rt.get_static("com/google/gson/internal/LinkedTreeMap", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 160; continue 'run; }
pc = 146; continue 'run;
}
146 => {
s0i = l13i;
s1i = 1i32;
if s0i == s1i { pc = 160; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
160 => {
s0a = l0a.clone();
s1a = l5a.clone();
rt.enter(crate::m1_library_gson::c76::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 171; continue 'run;
}
171 => {
s0i = l2i;
if s0i == 0 { pc = 178; continue 'run; }
pc = 175; continue 'run;
}
175 => {
pc = 378; continue 'run;
}
178 => {
pc = 370; continue 'run;
}
181 => {
s0i = l8i;
s1i = 2i32;
if s0i != s1i { pc = 304; continue 'run; }
pc = 187; continue 'run;
}
187 => {
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l9a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l10a = s0a.take();
s0a = l10a.clone();
if s0a.is_none() { pc = 214; continue 'run; }
pc = 206; continue 'run;
}
206 => {
s0a = l10a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 215; continue 'run;
}
214 => {
s0i = 0i32;
pc = 215; continue 'run;
}
215 => {
l11i = s0i;
s0a = l9a.clone();
if s0a.is_none() { pc = 230; continue 'run; }
pc = 222; continue 'run;
}
222 => {
s0a = l9a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s0a)?.i();
pc = 231; continue 'run;
}
230 => {
s0i = 0i32;
pc = 231; continue 'run;
}
231 => {
l12i = s0i;
s0i = l12i;
s1i = l11i;
s0i = s0i.wrapping_sub(s1i);
l13i = s0i;
s0i = l13i;
s1i = 1i32;
if s0i == s1i { pc = 255; continue 'run; }
pc = 246; continue 'run;
}
246 => {
s0i = l13i;
if s0i != 0 { pc = 263; continue 'run; }
pc = 251; continue 'run;
}
251 => {
s0i = l2i;
if s0i != 0 { pc = 263; continue 'run; }
pc = 255; continue 'run;
}
255 => {
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 294; continue 'run;
}
263 => {
s0i = rt.get_static("com/google/gson/internal/LinkedTreeMap", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 283; continue 'run; }
pc = 269; continue 'run;
}
269 => {
s0i = l13i;
s1i = -1i32;
if s0i == s1i { pc = 283; continue 'run; }
pc = 275; continue 'run;
}
275 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
283 => {
s0a = l0a.clone();
s1a = l4a.clone();
rt.enter(crate::m1_library_gson::c76::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 294; continue 'run;
}
294 => {
s0i = l2i;
if s0i == 0 { pc = 301; continue 'run; }
pc = 298; continue 'run;
}
298 => {
pc = 378; continue 'run;
}
301 => {
pc = 370; continue 'run;
}
304 => {
s0i = l8i;
if s0i != 0 { pc = 324; continue 'run; }
pc = 309; continue 'run;
}
309 => {
s0a = l3a.clone();
s1i = l6i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0i = l2i;
if s0i == 0 { pc = 370; continue 'run; }
pc = 321; continue 'run;
}
321 => {
pc = 378; continue 'run;
}
324 => {
s0i = rt.get_static("com/google/gson/internal/LinkedTreeMap", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 350; continue 'run; }
pc = 330; continue 'run;
}
330 => {
s0i = l8i;
s1i = -1i32;
if s0i == s1i { pc = 350; continue 'run; }
pc = 336; continue 'run;
}
336 => {
s0i = l8i;
s1i = 1i32;
if s0i == s1i { pc = 350; continue 'run; }
pc = 342; continue 'run;
}
342 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
350 => {
s0a = l3a.clone();
s1i = l6i;
s2i = l7i;
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0i = l2i;
if s0i != 0 { pc = 370; continue 'run; }
pc = 367; continue 'run;
}
367 => {
pc = 378; continue 'run;
}
370 => {
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
pc = 2; continue 'run;
}
378 => {
return Ok(Value::Void);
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
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l4a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
if s0a.is_none() { pc = 39; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l4a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l3a.clone();
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l3a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l2a.clone();
if s1a.is_none() { pc = 67; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s1a = l2a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s1a)?.i();
pc = 68; continue 'run;
}
67 => {
s1i = 0i32;
pc = 68; continue 'run;
}
68 => {
s2a = l4a.clone();
if s2a.is_none() { pc = 81; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s2a = l4a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s2a)?.i();
pc = 82; continue 'run;
}
81 => {
s2i = 0i32;
pc = 82; continue 'run;
}
82 => {
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s1a)?.i();
s2a = l5a.clone();
if s2a.is_none() { pc = 108; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s2a = l5a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s2a)?.i();
pc = 109; continue 'run;
}
108 => {
s2i = 0i32;
pc = 109; continue 'run;
}
109 => {
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "left", &s0a, Value::R(s1a.clone()))?;
s0a = l5a.clone();
if s0a.is_none() { pc = 39; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l5a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
pc = 39; continue 'run;
}
39 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
rt.enter(crate::m1_library_gson::c76::m15, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l2a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "right", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l3a.clone();
if s1a.is_none() { pc = 67; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s1a = l3a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s1a)?.i();
pc = 68; continue 'run;
}
67 => {
s1i = 0i32;
pc = 68; continue 'run;
}
68 => {
s2a = l5a.clone();
if s2a.is_none() { pc = 81; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s2a = l5a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s2a)?.i();
pc = 82; continue 'run;
}
81 => {
s2i = 0i32;
pc = 82; continue 'run;
}
82 => {
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0a = l2a.clone();
s1a = l1a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s1a)?.i();
s2a = l4a.clone();
if s2a.is_none() { pc = 108; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s2a = l4a.clone();
s2i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "height", "I", &s2a)?.i();
pc = 109; continue 'run;
}
108 => {
s2i = 0i32;
pc = 109; continue 'run;
}
109 => {
s1i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "entrySet", "Lcom/google/gson/internal/LinkedTreeMap$EntrySet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 23; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/LinkedTreeMap$EntrySet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
rt.enter(crate::m1_library_gson::c71::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/gson/internal/LinkedTreeMap", "entrySet", &s1a, Value::R(s2a.clone()))?;
l1a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "keySet", "Lcom/google/gson/internal/LinkedTreeMap$KeySet;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 23; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/internal/LinkedTreeMap$KeySet")?;
s2a = s1a.clone(); 
s3a = l0a.clone();
rt.enter(crate::m1_library_gson::c73::m0, &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/gson/internal/LinkedTreeMap", "keySet", &s1a, Value::R(s2a.clone()))?;
l1a = s0a.take();
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Deserialization is unsupported"));
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("com/google/gson/internal/LinkedTreeMap"));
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
rt.put_static("com/google/gson/internal/LinkedTreeMap", "$assertionsDisabled", Value::I(s0i))?;
s0a = rt.new_object("com/google/gson/internal/LinkedTreeMap$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_library_gson::c69::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/google/gson/internal/LinkedTreeMap", "NATURAL_ORDER", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/LinkedTreeMap",
    super_name: "java/util/AbstractMap",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;Z)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "find", descriptor: "(Ljava/lang/Object;Z)Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TK;Z)Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "findByObject", descriptor: "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "findByEntry", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Map$Entry<**>;)Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equal", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeInternal", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap$Node;Z)V", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "removeInternalByKey", descriptor: "(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Object;)Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "replaceInParent", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap$Node;Lcom/google/gson/internal/LinkedTreeMap$Node;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "rebalance", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap$Node;Z)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "rotateLeft", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap$Node;)V", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "rotateRight", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap$Node;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "entrySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NATURAL_ORDER", descriptor: "Ljava/util/Comparator;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Comparator<Ljava/lang/Comparable;>;"), annotations: &[] } }, FieldInfo { name: "comparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Comparator<-TK;>;"), annotations: &[] } }, FieldInfo { name: "allowNullValues", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "root", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "modCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "header", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "entrySet", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$EntrySet;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/google/gson/internal/LinkedTreeMap<TK;TV;>.EntrySet;"), annotations: &[] } }, FieldInfo { name: "keySet", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$KeySet;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/google/gson/internal/LinkedTreeMap<TK;TV;>.KeySet;"), annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/util/AbstractMap<TK;TV;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
