#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", &s0a, Value::R(s1a.clone()))?;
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
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
s1a = Some(rt.intern("range must not be empty, but was %s"));
s2a = l1a.clone();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m7"), &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", "Ljava/util/List;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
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
let mut l3a: Ref = None;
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
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 35; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$Builder", "add", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 7; continue 'run;
}
35 => {
s0a = l0a.clone();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", "Ljava/util/List;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$Builder", "addAll", "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.new_object("com/google/common/collect/ImmutableList$Builder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", "Ljava/util/List;", &s2a)?.r();
s2i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s2a.clone())])?.i();
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m1, &[Value::R(s1a.clone()), Value::I(s2i)])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", "Ljava/util/List;", &s0a)?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m0, &[]))?.r();
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$Builder", "ranges", "Ljava/util/List;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m55, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
pc = 40; continue 'run;
}
40 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 131; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
pc = 59; continue 'run;
}
59 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 122; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "peek", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l4a = s0a.take();
s0a = l3a.clone();
s1a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isConnected", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 122; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
s1a = Some(rt.intern("Overlapping ranges not permitted but found %s overlapping %s"));
s2a = l3a.clone();
s3a = l4a.clone();
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m23"), &[Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?;
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/PeekingIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "span", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 59; continue 'run;
}
122 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 40; continue 'run;
}
131 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "build", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 147; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
147 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 175; continue 'run; }
pc = 155; continue 'run;
}
155 => {
s0a = l3a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m11, &[Value::R(s0a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 175; continue 'run; }
pc = 171; continue 'run;
}
171 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m3, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
175 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lcom/google/common/collect/RangeSet;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet$Builder;)Lcom/google/common/collect/ImmutableRangeSet$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;)Lcom/google/common/collect/ImmutableRangeSet$Builder<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableRangeSet<TC;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ranges", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/List<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<C::Ljava/lang/Comparable<*>;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
