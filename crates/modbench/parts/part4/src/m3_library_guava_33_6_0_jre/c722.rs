#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "java/util/Collection")?;
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 35; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Lists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c722::m4, &[Value::R(s0a.clone())]))?.r();
pc = 35; continue 'run;
}
35 => {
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m16, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("com/google/common/collect/Lists$TransformingRandomAccessList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c718::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 28; continue 'run;
}
19 => {
s0a = rt.new_object("com/google/common/collect/Lists$TransformingSequentialList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c720::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 28; continue 'run;
}
28 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
10 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i != 0 { pc = 19; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
19 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = l3i;
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 43; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
43 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 98; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 98; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0i = 0i32;
l4i = s0i;
pc = 60; continue 'run;
}
60 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 96; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l0a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l2a.clone();
s2i = l4i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 90; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
90 => {
l4i = l4i.wrapping_add(1i32);
pc = 60; continue 'run;
}
96 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
98 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Lists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c722::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "()Ljava/util/ListIterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 20; continue 'run;
}
20 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/ListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "previousIndex", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
49 => {
s0i = -1i32;
return Ok(Value::I(s0i));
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
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
if s0a.is_some() { pc = 39; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
l3i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 36; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l3i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
if s0a.is_some() { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
30 => {
l3i = l3i.wrapping_add(1i32);
pc = 13; continue 'run;
}
36 => {
pc = 68; continue 'run;
}
39 => {
s0i = 0i32;
l3i = s0i;
pc = 41; continue 'run;
}
41 => {
s0i = l3i;
s1i = l2i;
if s0i >= s1i { pc = 68; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l3i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
62 => {
l3i = l3i.wrapping_add(1i32);
pc = 41; continue 'run;
}
68 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/RandomAccess"));
if s0i == 0 { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Lists").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c722::m27, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
13 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Interface, "java/util/List", "listIterator", "(I)Ljava/util/ListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 26; continue 'run;
}
26 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/ListIterator", "previous", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 26; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/ListIterator", "nextIndex", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
55 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 38; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l2i;
if s0i < 0 { pc = 35; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
if s0a.is_some() { pc = 29; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
29 => {
l2i = l2i.wrapping_add(-1i32);
pc = 13; continue 'run;
}
35 => {
pc = 73; continue 'run;
}
38 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
pc = 47; continue 'run;
}
47 => {
s0i = l2i;
if s0i < 0 { pc = 73; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2i = l2i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 67; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
67 => {
l2i = l2i.wrapping_add(-1i32);
pc = 47; continue 'run;
}
73 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Lists",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newArrayList", descriptor: "()Ljava/util/ArrayList;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/ArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newArrayList", descriptor: "([Ljava/lang/Object;)Ljava/util/ArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E:Ljava/lang/Object;>([TE;)Ljava/util/ArrayList<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "newArrayList", descriptor: "(Ljava/lang/Iterable;)Ljava/util/ArrayList;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/ArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newArrayList", descriptor: "(Ljava/util/Iterator;)Ljava/util/ArrayList;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Iterator<+TE;>;)Ljava/util/ArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeArrayListCapacity", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newArrayListWithCapacity", descriptor: "(I)Ljava/util/ArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/ArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newArrayListWithExpectedSize", descriptor: "(I)Ljava/util/ArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/ArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedList", descriptor: "()Ljava/util/LinkedList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/LinkedList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedList", descriptor: "(Ljava/lang/Iterable;)Ljava/util/LinkedList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/LinkedList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newCopyOnWriteArrayList", descriptor: "()Ljava/util/concurrent/CopyOnWriteArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/concurrent/CopyOnWriteArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newCopyOnWriteArrayList", descriptor: "(Ljava/lang/Iterable;)Ljava/util/concurrent/CopyOnWriteArrayList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/concurrent/CopyOnWriteArrayList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;[TE;)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;TE;[TE;)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cartesianProduct", descriptor: "(Ljava/util/List;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/List<+TB;>;>;)Ljava/util/List<Ljava/util/List<TB;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cartesianProduct", descriptor: "([Ljava/util/List;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<B:Ljava/lang/Object;>([Ljava/util/List<+TB;>;)Ljava/util/List<Ljava/util/List<TB;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Ljava/util/List;Lcom/google/common/base/Function;)Ljava/util/List;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;T:Ljava/lang/Object;>(Ljava/util/List<TF;>;Lcom/google/common/base/Function<-TF;+TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "partition", descriptor: "(Ljava/util/List;I)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;I)Ljava/util/List<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "charactersOf", descriptor: "(Ljava/lang/String;)Lcom/google/common/collect/ImmutableList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;)Lcom/google/common/collect/ImmutableList<Ljava/lang/Character;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "charactersOf", descriptor: "(Ljava/lang/CharSequence;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/CharSequence;)Ljava/util/List<Ljava/lang/Character;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "(Ljava/util/List;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCodeImpl", descriptor: "(Ljava/util/List;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "equalsImpl", descriptor: "(Ljava/util/List;Ljava/lang/Object;)Z", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAllImpl", descriptor: "(Ljava/util/List;ILjava/lang/Iterable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/List<TE;>;ILjava/lang/Iterable<+TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOfImpl", descriptor: "(Ljava/util/List;Ljava/lang/Object;)I", is_static: true, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<*>;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOfRandomAccess", descriptor: "(Ljava/util/List;Ljava/lang/Object;)I", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<*>;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOfImpl", descriptor: "(Ljava/util/List;Ljava/lang/Object;)I", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/List<*>;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOfRandomAccess", descriptor: "(Ljava/util/List;Ljava/lang/Object;)I", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<*>;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "listIteratorImpl", descriptor: "(Ljava/util/List;I)Ljava/util/ListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/List<TE;>;I)Ljava/util/ListIterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subListImpl", descriptor: "(Ljava/util/List;II)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/List<TE;>;II)Ljava/util/List<TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
