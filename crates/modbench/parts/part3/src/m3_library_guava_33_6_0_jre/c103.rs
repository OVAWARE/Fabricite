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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder")?;
s2a = s1a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c102::m0, &[Value::R(s2a.clone())])?;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "holderHead", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "holderHead", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s1a)?.r();
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "holderTail", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "omitNullValues", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "omitEmptyValues", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "className", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s2a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(I)Ljava/lang/String;", &[Value::I(s2i)])?.r();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m24, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m20, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 25; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/CharSequence")?;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = 1i32;
pc = 24; continue 'run;
}
23 => {
s0i = 0i32;
pc = 24; continue 'run;
}
24 => {
return Ok(Value::I(s0i));
}
25 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 42; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
s0i = rt.invoke(Call::Interface, "java/util/Collection", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
42 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i == 0 { pc = 59; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
59 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Optional"));
if s0i == 0 { pc = 82; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Optional")?;
s0i = rt.invoke(Call::Virtual, "java/util/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 80; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = 1i32;
pc = 81; continue 'run;
}
80 => {
s0i = 0i32;
pc = 81; continue 'run;
}
81 => {
return Ok(Value::I(s0i));
}
82 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/OptionalInt"));
if s0i == 0 { pc = 105; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/OptionalInt")?;
s0i = rt.invoke(Call::Virtual, "java/util/OptionalInt", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 103; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0i = 1i32;
pc = 104; continue 'run;
}
103 => {
s0i = 0i32;
pc = 104; continue 'run;
}
104 => {
return Ok(Value::I(s0i));
}
105 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/OptionalLong"));
if s0i == 0 { pc = 128; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/OptionalLong")?;
s0i = rt.invoke(Call::Virtual, "java/util/OptionalLong", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 126; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0i = 1i32;
pc = 127; continue 'run;
}
126 => {
s0i = 0i32;
pc = 127; continue 'run;
}
127 => {
return Ok(Value::I(s0i));
}
128 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/OptionalDouble"));
if s0i == 0 { pc = 151; continue 'run; }
pc = 135; continue 'run;
}
135 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/OptionalDouble")?;
s0i = rt.invoke(Call::Virtual, "java/util/OptionalDouble", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 149; continue 'run; }
pc = 145; continue 'run;
}
145 => {
s0i = 1i32;
pc = 150; continue 'run;
}
149 => {
s0i = 0i32;
pc = 150; continue 'run;
}
150 => {
return Ok(Value::I(s0i));
}
151 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/base/Optional"));
if s0i == 0 { pc = 174; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/base/Optional")?;
s0i = rt.invoke(Call::Virtual, "com/google/common/base/Optional", "isPresent", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 172; continue 'run; }
pc = 168; continue 'run;
}
168 => {
s0i = 1i32;
pc = 173; continue 'run;
}
172 => {
s0i = 0i32;
pc = 173; continue 'run;
}
173 => {
return Ok(Value::I(s0i));
}
174 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 197; continue 'run; }
pc = 184; continue 'run;
}
184 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Static, "java/lang/reflect/Array", "getLength", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 195; continue 'run; }
pc = 191; continue 'run;
}
191 => {
s0i = 1i32;
pc = 196; continue 'run;
}
195 => {
s0i = 0i32;
pc = 196; continue 'run;
}
196 => {
return Ok(Value::I(s0i));
}
197 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "omitNullValues", "Z", &s0a)?.i();
l1i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "omitEmptyValues", "Z", &s0a)?.i();
l2i = s0i;
s0a = Some(rt.intern(""));
l3a = s0a.take();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = 32i32;
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "className", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 123i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "holderHead", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s0a)?.r();
s0a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "next", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s0a)?.r();
l5a = s0a.take();
pc = 45; continue 'run;
}
45 => {
s0a = l5a.clone();
if s0a.is_none() { pc = 194; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l5a.clone();
s0a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "value", "Ljava/lang/Object;", &s0a)?.r();
l6a = s0a.take();
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/base/MoreObjects$ToStringHelper$UnconditionalValueHolder"));
if s0i != 0 { pc = 89; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l6a.clone();
if s0a.is_some() { pc = 77; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = l1i;
if s0i != 0 { pc = 184; continue 'run; }
pc = 74; continue 'run;
}
74 => {
pc = 89; continue 'run;
}
77 => {
s0i = l2i;
if s0i == 0 { pc = 89; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l6a.clone();
s0i = rt.init("com/google/common/base/MoreObjects$ToStringHelper").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m17, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 184; continue 'run; }
pc = 89; continue 'run;
}
89 => {
s0a = l4a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = Some(rt.intern(", "));
l3a = s0a.take();
s0a = l5a.clone();
s0a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "name", "Ljava/lang/String;", &s0a)?.r();
if s0a.is_none() { pc = 123; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = l4a.clone();
s1a = l5a.clone();
s1a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "name", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 61i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 123; continue 'run;
}
123 => {
s0a = l6a.clone();
if s0a.is_none() { pc = 176; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isArray", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 176; continue 'run; }
pc = 139; continue 'run;
}
139 => {
s0i = 1i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l6a.clone();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
l7a = s0a.take();
s0a = l7a.clone();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "deepToString", "([Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l4a.clone();
s1a = l8a.clone();
s2i = 1i32;
s3a = l8a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s3a.clone())])?.i();
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
pc = 184; continue 'run;
}
176 => {
s0a = l4a.clone();
s1a = l6a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 184; continue 'run;
}
184 => {
s0a = l5a.clone();
s0a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "next", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s0a)?.r();
l5a = s0a.take();
pc = 45; continue 'run;
}
194 => {
s0a = l4a.clone();
s1i = 125i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.new_object("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder")?;
s1a = s0a.clone(); 
rt.enter(crate::m3_library_guava_33_6_0_jre::c102::m0, &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "holderTail", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s1a)?.r();
s2a = l1a.clone();
s3a = s2a.clone(); s2a = s1a.clone(); s1a = s3a.clone(); 
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "next", &s2a, Value::R(s3a.clone()))?;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "holderTail", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m19, &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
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
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/base/MoreObjects$ToStringHelper$UnconditionalValueHolder")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c101::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/base/MoreObjects$ToStringHelper", "holderTail", "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", &s1a)?.r();
s2a = l1a.clone();
s3a = s2a.clone(); s2a = s1a.clone(); s1a = s3a.clone(); 
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper$ValueHolder", "next", &s2a, Value::R(s3a.clone()))?;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper", "holderTail", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m22, &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper$UnconditionalValueHolder", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l3a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.put_field("com/google/common/base/MoreObjects$ToStringHelper$UnconditionalValueHolder", "name", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c103::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/base/MoreObjects$ToStringHelper",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "omitNullValues", descriptor: "()Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "omitEmptyValues", descriptor: "()Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;Z)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;C)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;D)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;F)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;I)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/String;J)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(Z)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(C)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(D)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(F)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(I)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addValue", descriptor: "(J)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "(Ljava/lang/Object;)Z", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addHolder", descriptor: "()Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addHolder", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addHolder", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addUnconditionalHolder", descriptor: "()Lcom/google/common/base/MoreObjects$ToStringHelper$UnconditionalValueHolder;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addUnconditionalHolder", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addUnconditionalHolder", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Lcom/google/common/base/MoreObjects$ToStringHelper;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;Lcom/google/common/base/MoreObjects$1;)V", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "className", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "holderHead", descriptor: "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "holderTail", descriptor: "Lcom/google/common/base/MoreObjects$ToStringHelper$ValueHolder;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "omitNullValues", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "omitEmptyValues", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
