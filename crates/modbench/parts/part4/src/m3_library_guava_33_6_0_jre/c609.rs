#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m23, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "ranges", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasLowerBound", "()Z", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedBelow", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c661::m40, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Range")?;
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "hasUpperBound", "()Z", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedAbove", &s0a, Value::I(s1i))?;
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedBelow", "Z", &s0a)?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 52; continue 'run;
}
52 => {
l2i = l2i.wrapping_add(1i32);
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedAbove", "Z", &s0a)?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 62; continue 'run;
}
62 => {
l2i = l2i.wrapping_add(1i32);
pc = 65; continue 'run;
}
65 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "size", &s0a, Value::I(s1i))?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "size", "I", &s1a)?.i();
s0i = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m76"), &[Value::I(s0i), Value::I(s1i)]))?.i();
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedBelow", "Z", &s0a)?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = l1i;
if s0i != 0 { pc = 26; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c422::m15"), &[]))?.r();
pc = 42; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l1i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s0a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
pc = 42; continue 'run;
}
42 => {
l2a = s0a.take();
pc = 61; continue 'run;
}
46 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s0a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
l2a = s0a.take();
pc = 61; continue 'run;
}
61 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedAbove", "Z", &s0a)?.i();
if s0i == 0 { pc = 85; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 85; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c422::m16"), &[]))?.r();
l3a = s0a.take();
pc = 113; continue 'run;
}
85 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableRangeSet$ComplementRanges", "positiveBoundedBelow", "Z", &s2a)?.i();
if s2i == 0 { pc = 101; continue 'run; }
pc = 97; continue 'run;
}
97 => {
s2i = 0i32;
pc = 102; continue 'run;
}
101 => {
s2i = 1i32;
pc = 102; continue 'run;
}
102 => {
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
l3a = s0a.take();
pc = 113; continue 'run;
}
113 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m47, &[Value::R(s0a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$ComplementRanges", "get", "(I)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$ComplementRanges",
    super_name: "com/google/common/collect/ImmutableList",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lcom/google/common/collect/Range;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ranges", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }, FieldInfo { name: "positiveBoundedBelow", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "positiveBoundedAbove", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable;>Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] },
    record: &[],
};
