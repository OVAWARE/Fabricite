#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/collect/ImmutableRangeSet$1", "val$length", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/common/collect/ImmutableRangeSet$1", "val$fromIndex", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$1", "val$range", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m23, &[Value::R(s0a.clone())])?;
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
s0i = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$length", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
s1i = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$length", "I", &s1a)?.i();
s0i = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m76"), &[Value::I(s0i), Value::I(s1i)]))?.i();
s0i = l1i;
if s0i == 0 { pc = 23; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$length", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i != s1i { pc = 50; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$fromIndex", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$range", "Lcom/google/common/collect/Range;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
50 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "this$0", "Lcom/google/common/collect/ImmutableRangeSet;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m42, &[Value::R(s0a.clone())]))?.r();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableRangeSet$1", "val$fromIndex", "I", &s2a)?.i();
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableRangeSet$1", "get", "(I)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$1",
    super_name: "com/google/common/collect/ImmutableList",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableRangeSet;IILcom/google/common/collect/Range;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Lcom/google/common/collect/Range;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$length", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$fromIndex", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$range", descriptor: "Lcom/google/common/collect/Range;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/ImmutableRangeSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] },
    record: &[],
};
