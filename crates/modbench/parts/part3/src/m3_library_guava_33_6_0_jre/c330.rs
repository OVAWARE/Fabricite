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
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c807::m0"), &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "entryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m42"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "descendingEntryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = None;
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m42"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "entryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m48"), &[Value::R(s0a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "descendingEntryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m48"), &[Value::R(s0a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "firstEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "lastEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 17; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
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
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "headMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "lastEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s2i = 1i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "headMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "lastEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "firstEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "firstEntry", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "lowerEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m85"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "floorEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m85"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "ceilingEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m85"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "higherEntry", "(Ljava/lang/Object;)Ljava/util/Map$Entry;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c825::m85"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 1i32;
s3a = l2a.clone();
s4i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "subMap", "(Ljava/lang/Object;ZLjava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s2i = 0i32;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "headMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "tailMap", "(Ljava/lang/Object;Z)Ljava/util/NavigableMap;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/Maps$NavigableKeySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c811::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "navigableKeySet", "()Ljava/util/NavigableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractNavigableMap", "descendingMap", "()Ljava/util/NavigableMap;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/NavigableMap", "navigableKeySet", "()Ljava/util/NavigableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/AbstractNavigableMap$DescendingMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c329::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractNavigableMap",
    super_name: "com/google/common/collect/Maps$IteratorBasedAbstractMap",
    interfaces: &["java/util/NavigableMap"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "firstEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pollFirstEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pollLastEntry", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "firstKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "lastKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "lowerEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "floorEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceilingEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "higherEntry", descriptor: "(Ljava/lang/Object;)Ljava/util/Map$Entry;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lowerKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "floorKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "ceilingKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "higherKey", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingEntryIterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Iterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subMap", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TK;)Ljava/util/SortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "headMap", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/SortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "tailMap", descriptor: "(Ljava/lang/Object;)Ljava/util/SortedMap;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)Ljava/util/SortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "navigableKeySet", descriptor: "()Ljava/util/NavigableSet;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/NavigableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Set<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingKeySet", descriptor: "()Ljava/util/NavigableSet;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/NavigableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "descendingMap", descriptor: "()Ljava/util/NavigableMap;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/NavigableMap<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x420, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/Maps$IteratorBasedAbstractMap<TK;TV;>;Ljava/util/NavigableMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
