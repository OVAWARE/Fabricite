#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "java/util/Collection")?;
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 30; continue 'run;
}
21 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m8, &[Value::R(s0a.clone())]))?.r();
pc = 30; continue 'run;
}
30 => {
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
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

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashSet")?;
s1a = s0a.clone(); 
s2i = l0i;
s2i = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m9, &[Value::I(s2i)]))?.i();
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/LinkedHashSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.check_cast(s2a.take(), "java/util/Collection")?;
rt.invoke(Call::Special, "java/util/LinkedHashSet", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = rt.new_object("java/util/LinkedHashSet")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashSet", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s0i = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0i = l1i;
s1a = l3a.clone();
if s1a.is_none() { pc = 37; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 38; continue 'run;
}
37 => {
s1i = 0i32;
pc = 38; continue 'run;
}
38 => {
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
s0i = l1i;
s1i = -1i32;
s0i = s0i ^ s1i;
s1i = -1i32;
s0i = s0i ^ s1i;
l1i = s0i;
pc = 9; continue 'run;
}
49 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/Set"));
if s0i == 0 { pc = 53; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Set")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s1a = l2a.clone();
s1i = match rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i != s1i { pc = 48; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Set", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 48; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0i = 1i32;
pc = 49; continue 'run;
}
48 => {
s0i = 0i32;
pc = 49; continue 'run;
}
49 => {
return Ok(Value::I(s0i));
}
50 => {
l3a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
53 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 50; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 50; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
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
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 29; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = l2i;
s1a = l0a.clone();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s0i = s0i | s1i;
l2i = s0i;
pc = 2; continue 'run;
}
29 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multiset"));
if s0i == 0 { pc = 22; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset")?;
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "elementSet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Set"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 55; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
55 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Sets",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "immutableEnumSet", descriptor: "(Ljava/lang/Enum;[Ljava/lang/Enum;)Lcom/google/common/collect/ImmutableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E:Ljava/lang/Enum<TE;>;>(TE;[TE;)Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immutableEnumSet", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/lang/Iterable<TE;>;)Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableEnumSet", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>()Ljava/util/stream/Collector<TE;*Lcom/google/common/collect/ImmutableSet<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newEnumSet", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Class;)Ljava/util/EnumSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/lang/Iterable<TE;>;Ljava/lang/Class<TE;>;)Ljava/util/EnumSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSet", descriptor: "()Ljava/util/HashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/HashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSet", descriptor: "([Ljava/lang/Object;)Ljava/util/HashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<E:Ljava/lang/Object;>([TE;)Ljava/util/HashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSet", descriptor: "(Ljava/lang/Iterable;)Ljava/util/HashSet;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/HashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSet", descriptor: "(Ljava/util/Iterator;)Ljava/util/HashSet;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Iterator<+TE;>;)Ljava/util/HashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSetWithExpectedSize", descriptor: "(I)Ljava/util/HashSet;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/HashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newConcurrentHashSet", descriptor: "()Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newConcurrentHashSet", descriptor: "(Ljava/lang/Iterable;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedHashSet", descriptor: "()Ljava/util/LinkedHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/LinkedHashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedHashSet", descriptor: "(Ljava/lang/Iterable;)Ljava/util/LinkedHashSet;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/LinkedHashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedHashSetWithExpectedSize", descriptor: "(I)Ljava/util/LinkedHashSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/LinkedHashSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newTreeSet", descriptor: "()Ljava/util/TreeSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable;>()Ljava/util/TreeSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newTreeSet", descriptor: "(Ljava/lang/Iterable;)Ljava/util/TreeSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/TreeSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newTreeSet", descriptor: "(Ljava/util/Comparator;)Ljava/util/TreeSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Comparator<-TE;>;)Ljava/util/TreeSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newIdentityHashSet", descriptor: "()Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newCopyOnWriteArraySet", descriptor: "()Ljava/util/concurrent/CopyOnWriteArraySet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/concurrent/CopyOnWriteArraySet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newCopyOnWriteArraySet", descriptor: "(Ljava/lang/Iterable;)Ljava/util/concurrent/CopyOnWriteArraySet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<+TE;>;)Ljava/util/concurrent/CopyOnWriteArraySet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "complementOf", descriptor: "(Ljava/util/Collection;)Ljava/util/EnumSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/util/Collection<TE;>;)Ljava/util/EnumSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "complementOf", descriptor: "(Ljava/util/Collection;Ljava/lang/Class;)Ljava/util/EnumSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/util/Collection<TE;>;Ljava/lang/Class<TE;>;)Ljava/util/EnumSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "makeComplementByHand", descriptor: "(Ljava/util/Collection;Ljava/lang/Class;)Ljava/util/EnumSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<E:Ljava/lang/Enum<TE;>;>(Ljava/util/Collection<TE;>;Ljava/lang/Class<TE;>;)Ljava/util/EnumSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newSetFromMap", descriptor: "(Ljava/util/Map;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Map<TE;Ljava/lang/Boolean;>;)Ljava/util/Set<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "union", descriptor: "(Ljava/util/Set;Ljava/util/Set;)Lcom/google/common/collect/Sets$SetView;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<+TE;>;Ljava/util/Set<+TE;>;)Lcom/google/common/collect/Sets$SetView<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersection", descriptor: "(Ljava/util/Set;Ljava/util/Set;)Lcom/google/common/collect/Sets$SetView;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<TE;>;Ljava/util/Set<*>;)Lcom/google/common/collect/Sets$SetView<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Ljava/util/Set;Ljava/util/Set;)Lcom/google/common/collect/Sets$SetView;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<TE;>;Ljava/util/Set<*>;)Lcom/google/common/collect/Sets$SetView<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "symmetricDifference", descriptor: "(Ljava/util/Set;Ljava/util/Set;)Lcom/google/common/collect/Sets$SetView;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<+TE;>;Ljava/util/Set<+TE;>;)Lcom/google/common/collect/Sets$SetView<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/util/Set;Lcom/google/common/base/Predicate;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<TE;>;Lcom/google/common/base/Predicate<-TE;>;)Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/util/SortedSet;Lcom/google/common/base/Predicate;)Ljava/util/SortedSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/SortedSet<TE;>;Lcom/google/common/base/Predicate<-TE;>;)Ljava/util/SortedSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/util/NavigableSet;Lcom/google/common/base/Predicate;)Ljava/util/NavigableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/NavigableSet<TE;>;Lcom/google/common/base/Predicate<-TE;>;)Ljava/util/NavigableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cartesianProduct", descriptor: "(Ljava/util/List;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<B:Ljava/lang/Object;>(Ljava/util/List<+Ljava/util/Set<+TB;>;>;)Ljava/util/Set<Ljava/util/List<TB;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cartesianProduct", descriptor: "([Ljava/util/Set;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<B:Ljava/lang/Object;>([Ljava/util/Set<+TB;>;)Ljava/util/Set<Ljava/util/List<TB;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "powerSet", descriptor: "(Ljava/util/Set;)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<TE;>;)Ljava/util/Set<Ljava/util/Set<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combinations", descriptor: "(Ljava/util/Set;I)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Set<TE;>;I)Ljava/util/Set<Ljava/util/Set<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCodeImpl", descriptor: "(Ljava/util/Set;)I", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Set<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "equalsImpl", descriptor: "(Ljava/util/Set;Ljava/lang/Object;)Z", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Set<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiableNavigableSet", descriptor: "(Ljava/util/NavigableSet;)Ljava/util/NavigableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/NavigableSet<TE;>;)Ljava/util/NavigableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronizedNavigableSet", descriptor: "(Ljava/util/NavigableSet;)Ljava/util/NavigableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/NavigableSet<TE;>;)Ljava/util/NavigableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAllImpl", descriptor: "(Ljava/util/Set;Ljava/util/Iterator;)Z", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Set<*>;Ljava/util/Iterator<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAllImpl", descriptor: "(Ljava/util/Set;Ljava/util/Collection;)Z", is_static: true, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Set<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "subSet", descriptor: "(Ljava/util/NavigableSet;Lcom/google/common/collect/Range;)Ljava/util/NavigableSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K::Ljava/lang/Comparable<-TK;>;>(Ljava/util/NavigableSet<TK;>;Lcom/google/common/collect/Range<TK;>;)Ljava/util/NavigableSet<TK;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
