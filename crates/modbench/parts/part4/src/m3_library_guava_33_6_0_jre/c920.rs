#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0i == 0 { pc = 41; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "encloses", "(Lcom/google/common/collect/Range;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 38; continue 'run; }
pc = 36; continue 'run;
}
36 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
38 => {
pc = 7; continue 'run;
}
41 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
if s0i == 0 { pc = 36; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "add", "(Lcom/google/common/collect/Range;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 7; continue 'run;
}
36 => {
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
if s0i == 0 { pc = 36; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
rt.invoke(Call::Interface, "com/google/common/collect/RangeSet", "remove", "(Lcom/google/common/collect/Range;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 7; continue 'run;
}
36 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RangeSet",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Comparable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TC;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "rangeContaining", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/Range;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TC;)Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersects", descriptor: "(Lcom/google/common/collect/Range;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "encloses", descriptor: "(Lcom/google/common/collect/Range;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "enclosesAll", descriptor: "(Lcom/google/common/collect/RangeSet;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "enclosesAll", descriptor: "(Ljava/lang/Iterable;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "span", descriptor: "()Lcom/google/common/collect/Range;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/Range<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asRanges", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Set<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asDescendingSetOfRanges", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Set<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "complement", descriptor: "()Lcom/google/common/collect/RangeSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/RangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subRangeSet", descriptor: "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/RangeSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/Range<TC;>;)Lcom/google/common/collect/RangeSet<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/google/common/collect/Range;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/Range<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Lcom/google/common/collect/Range;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/Range<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lcom/google/common/collect/RangeSet;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Lcom/google/common/collect/RangeSet;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/collect/RangeSet<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;", "Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x601, signature: Some("<C::Ljava/lang/Comparable;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[("value", AnnotationValue::Str("Use ImmutableRangeSet or TreeRangeSet"))] }] },
    record: &[],
};
