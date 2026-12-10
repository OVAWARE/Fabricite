#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l2a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m23, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularImmutableSortedSet", "elements", &s0a, Value::R(s1a.clone()))?;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "internalArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "internalArrayStart", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "internalArrayEnd", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "reverse", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "asList", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "spliterator", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 16; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = match rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i < 0 { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
18 => {
l2a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 18; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multiset"));
if s0i == 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset")?;
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "elementSet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/SortedIterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c986::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i > s1i { pc = 44; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Special, "com/google/common/collect/ImmutableSortedSet", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
44 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 67; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
67 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 83; continue 'run;
}
83 => {
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l4a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "unsafeCompare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l6i = s0i;
s0i = l6i;
if s0i >= 0 { pc = 120; continue 'run; }
pc = 98; continue 'run;
}
98 => {
s0a = l2a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != 0 { pc = 109; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
109 => {
s0a = l2a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l5a = s0a.take();
pc = 154; continue 'run;
}
120 => {
s0i = l6i;
if s0i != 0 { pc = 147; continue 'run; }
pc = 125; continue 'run;
}
125 => {
s0a = l3a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
if s0i != 0 { pc = 136; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
136 => {
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
l4a = s0a.take();
pc = 154; continue 'run;
}
147 => {
s0i = l6i;
if s0i <= 0 { pc = 154; continue 'run; }
pc = 152; continue 'run;
}
152 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
154 => {
pc = 83; continue 'run;
}
157 => {
l6a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 157; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 157; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 157; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 157; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 157; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 157; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "unsafeComparator", "()Ljava/util/Comparator;", &[Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isPartialView", "()Z", &[Value::R(s0a.clone())])?.i();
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "copyIntoArray", "([Ljava/lang/Object;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Set"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Set")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
36 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 45; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
45 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l2a.clone();
s0i = rt.init("com/google/common/collect/SortedIterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c986::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 127; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l4a = s0a.take();
pc = 69; continue 'run;
}
69 => {
s0a = l4a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 117; continue 'run; }
pc = 79; continue 'run;
}
79 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l3a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 112; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l6a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "unsafeCompare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 114; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
114 => {
pc = 69; continue 'run;
}
117 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
119 => {
l4a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
123 => {
l4a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
127 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 119; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/util/NoSuchElementException") { s0a = Some(thrown.0); pc = 123; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s1a = l1a.clone();
s2i = 0i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "headIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
pc = 26; continue 'run;
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s1a = l1a.clone();
s2i = 1i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "headIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
pc = 26; continue 'run;
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s1a = l1a.clone();
s2i = 1i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "tailIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = None;
pc = 27; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s1a = l1a.clone();
s2i = 0i32;
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "tailIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
l2i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = None;
pc = 27; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l0a.clone();
s3a = l1a.clone();
s4i = l2i;
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "headIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "getSubSet", "(II)Lcom/google/common/collect/RegularImmutableSortedSet;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i < 0 { pc = 32; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
if s0i == 0 { pc = 30; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
pc = 31; continue 'run;
}
30 => {
s0i = l3i;
pc = 31; continue 'run;
}
31 => {
return Ok(Value::I(s0i));
}
32 => {
s0i = l3i;
s1i = -1i32;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "tailSetImpl", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = l3a.clone();
s2i = l4i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "headSetImpl", "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l1a.clone();
s3i = l2i;
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "tailIndex", "(Ljava/lang/Object;Z)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
s2a = l0a.clone();
s2i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s2a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "getSubSet", "(II)Lcom/google/common/collect/RegularImmutableSortedSet;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
l3i = s0i;
s0i = l3i;
if s0i < 0 { pc = 32; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l2i;
if s0i == 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = l3i;
pc = 31; continue 'run;
}
28 => {
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
pc = 31; continue 'run;
}
31 => {
return Ok(Value::I(s0i));
}
32 => {
s0i = l3i;
s1i = -1i32;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i != 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 14; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0i = l1i;
s1i = l2i;
if s0i >= s1i { pc = 40; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s3i = l1i;
s4i = l2i;
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "subList", "(II)Lcom/google/common/collect/ImmutableList;", &[Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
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
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "unsafeComparator", "()Ljava/util/Comparator;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/util/Collections", "binarySearch", "(Ljava/util/List;Ljava/lang/Object;Ljava/util/Comparator;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l2i = s0i;
pc = 25; continue 'run;
}
22 => {
l3a = s0a.take();
s0i = -1i32;
return Ok(Value::I(s0i));
}
25 => {
s0i = l2i;
if s0i < 0 { pc = 33; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0i = l2i;
pc = 34; continue 'run;
}
33 => {
s0i = -1i32;
pc = 34; continue 'run;
}
34 => {
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 22; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i > s1i { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
pc = 27; continue 'run;
}
15 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSortedAsList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c625::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "reverseOrder", "(Ljava/util/Comparator;)Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 22; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/collect/ImmutableSortedSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m1, &[Value::R(s0a.clone())]))?.r();
pc = 37; continue 'run;
}
22 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/RegularImmutableSortedSet", "elements", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "reverse", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 37; continue 'run;
}
37 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c637::m49, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularImmutableSortedSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/RegularImmutableSortedSet")?;
s1a = s0a.clone(); 
s2a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m1, &[]))?.r();
s3a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c944::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("com/google/common/collect/RegularImmutableSortedSet", "NATURAL_EMPTY_SET", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularImmutableSortedSet",
    super_name: "com/google/common/collect/ImmutableSortedSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;Ljava/util/Comparator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableList<TE;>;Ljava/util/Comparator<-TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "internalArray", descriptor: "()[Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "internalArrayStart", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "internalArrayEnd", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/UnmodifiableIterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Spliterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "unsafeBinarySearch", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyIntoArray", descriptor: "([Ljava/lang/Object;I)I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "lower", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "floor", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceiling", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "higher", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "headSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headIndex", descriptor: "(Ljava/lang/Object;Z)I", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;Z)I"), annotations: &[] }, default: None },
        MethodInfo { name: "subSetImpl", descriptor: "(Ljava/lang/Object;ZLjava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;ZTE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailSetImpl", descriptor: "(Ljava/lang/Object;Z)Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;Z)Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailIndex", descriptor: "(Ljava/lang/Object;Z)I", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;Z)I"), annotations: &[] }, default: None },
        MethodInfo { name: "unsafeComparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Comparator<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSubSet", descriptor: "(II)Lcom/google/common/collect/RegularImmutableSortedSet;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(II)Lcom/google/common/collect/RegularImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createAsList", descriptor: "()Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createDescendingSet", descriptor: "()Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "descendingIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NATURAL_EMPTY_SET", descriptor: "Lcom/google/common/collect/RegularImmutableSortedSet;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lcom/google/common/collect/RegularImmutableSortedSet<Ljava/lang/Comparable;>;"), annotations: &[] } }, FieldInfo { name: "elements", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableSortedSet<TE;>;"), annotations: &[] },
    record: &[],
};
