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
rt.put_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "val$completeRangeItr", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c292::m0"), &[Value::R(s0a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "val$completeRangeItr", "Ljava/util/Iterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 20; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "endOfData", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
return Ok(Value::R(s0a.clone()));
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "val$completeRangeItr", "Ljava/util/Iterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Range")?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "this$0", "Lcom/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1130::m15, &[Value::R(s0a.clone())]))?.r();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Range", "upperBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "compareTo", "(Lcom/google/common/collect/Cut;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i < 0 { pc = 61; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "endOfData", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
return Ok(Value::R(s0a.clone()));
}
61 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "this$0", "Lcom/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound;", &s1a)?.r();
s1a = rt.init("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1130::m15, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "intersection", "(Lcom/google/common/collect/Range;)Lcom/google/common/collect/Range;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "this$0", "Lcom/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1130::m16, &[Value::R(s0a.clone())]))?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Range", "contains", "(Ljava/lang/Comparable;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 99; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s0a = rt.get_field("com/google/common/collect/Range", "lowerBound", "Lcom/google/common/collect/Cut;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m39, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
99 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "endOfData", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2", "computeNext", "()Ljava/util/Map$Entry;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound$2",
    super_name: "com/google/common/collect/AbstractIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound;Ljava/util/Iterator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "()Ljava/util/Map$Entry;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("()Ljava/util/Map$Entry<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$completeRangeItr", descriptor: "Ljava/util/Iterator;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/TreeRangeSet$SubRangeSetRangesByLowerBound;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/AbstractIterator<Ljava/util/Map$Entry<Lcom/google/common/collect/Cut<TC;>;Lcom/google/common/collect/Range<TC;>;>;>;"), annotations: &[] },
    record: &[],
};
