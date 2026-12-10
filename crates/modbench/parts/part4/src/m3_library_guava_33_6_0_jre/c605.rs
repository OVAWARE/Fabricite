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
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c292::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "this$1", "Lcom/google/common/collect/ImmutableRangeSet$AsSet;", &s1a)?.r();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s1a)?.r();
s1a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s1a.clone())]))?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "reverse", "()Lcom/google/common/collect/ImmutableList;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "rangeItr", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m1, &[]))?.r();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "elemItr", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "elemItr", "Ljava/util/Iterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 64; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "rangeItr", "Ljava/util/Iterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 56; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "rangeItr", "Ljava/util/Iterator;", &s1a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "this$1", "Lcom/google/common/collect/ImmutableRangeSet$AsSet;", &s2a)?.r();
s2a = rt.init("com/google/common/collect/ImmutableRangeSet$AsSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c606::m20, &[Value::R(s2a.clone())]))?.r();
s1a = rt.init("com/google/common/collect/ContiguousSet").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c415::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ContiguousSet", "descendingIterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "elemItr", &s0a, Value::R(s1a.clone()))?;
pc = 0; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet$2", "endOfData", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
return Ok(Value::R(s0a.clone()));
}
64 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$AsSet$2", "elemItr", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Comparable")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$AsSet$2", "computeNext", "()Ljava/lang/Comparable;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$AsSet$2",
    super_name: "com/google/common/collect/AbstractIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet$AsSet;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "rangeItr", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Iterator<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }, FieldInfo { name: "elemItr", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Iterator<TC;>;"), annotations: &[] } }, FieldInfo { name: "this$1", descriptor: "Lcom/google/common/collect/ImmutableRangeSet$AsSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/AbstractIterator<TC;>;"), annotations: &[] },
    record: &[],
};
