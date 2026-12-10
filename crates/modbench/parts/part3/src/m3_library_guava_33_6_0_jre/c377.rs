#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = l1i;
s2a = l2a.clone();
s3a = None;
s0a = rt.init("com/google/common/collect/CollectSpliterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c377::m2, &[Value::I(s0i), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 18; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l1i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i == 0 { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m1, &[Value::I(s0i)]))?;
pc = 18; continue 'run;
}
18 => {
s0a = rt.new_object("com/google/common/collect/CollectSpliterators$1WithCharacteristics")?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = l0i;
s2a = rt.invoke(Call::Static, "java/util/stream/IntStream", "range", "(II)Ljava/util/stream/IntStream;", &[Value::I(s2i), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "spliterator", "()Ljava/util/Spliterator$OfInt;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
s4i = l1i;
s5a = l3a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c369::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l2a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = rt.new_object("com/google/common/collect/CollectSpliterators$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l2a.clone();
s4i = l1i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c367::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = rt.new_object("com/google/common/collect/CollectSpliterators$1Splitr")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c368::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3j = args.get(3).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
s1i = 16384i32;
s0i = s0i & s1i;
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
s1a = Some(rt.intern("flatMap does not support SUBSIZED characteristic"));
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m2, &[Value::I(s0i), Value::R(s1a.clone())]))?;
s0i = l2i;
s1i = 4i32;
s0i = s0i & s1i;
if s0i != 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0i = 1i32;
pc = 29; continue 'run;
}
28 => {
s0i = 0i32;
pc = 29; continue 'run;
}
29 => {
s1a = Some(rt.intern("flatMap does not support SORTED characteristic"));
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m2, &[Value::I(s0i), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = rt.new_object("com/google/common/collect/CollectSpliterators$FlatMapSpliteratorOfObject")?;
s1a = s0a.clone(); 
s2a = None;
s3a = l0a.clone();
s4a = l1a.clone();
s5i = l2i;
s6j = l3j;
rt.enter(crate::m3_library_guava_33_6_0_jre::c375::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::J(s6j)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/CollectSpliterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexed", descriptor: "(IILjava/util/function/IntFunction;)Ljava/util/Spliterator;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(IILjava/util/function/IntFunction<TT;>;)Ljava/util/Spliterator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexed", descriptor: "(IILjava/util/function/IntFunction;Ljava/util/Comparator;)Ljava/util/Spliterator;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(IILjava/util/function/IntFunction<TT;>;Ljava/util/Comparator<-TT;>;)Ljava/util/Spliterator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/Spliterator;ILjava/util/function/Function;)Ljava/util/Spliterator;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<InElementT:Ljava/lang/Object;OutElementT:Ljava/lang/Object;>(Ljava/util/Spliterator<TInElementT;>;ILjava/util/function/Function<-TInElementT;+TOutElementT;>;)Ljava/util/Spliterator<TOutElementT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Predicate;)Ljava/util/Spliterator;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Spliterator<TT;>;Ljava/util/function/Predicate<-TT;>;)Ljava/util/Spliterator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<InElementT:Ljava/lang/Object;OutElementT:Ljava/lang/Object;>(Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;Ljava/util/Spliterator<TOutElementT;>;>;IJ)Ljava/util/Spliterator<TOutElementT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMapToInt", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator$OfInt;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<InElementT:Ljava/lang/Object;>(Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;Ljava/util/Spliterator$OfInt;>;IJ)Ljava/util/Spliterator$OfInt;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMapToLong", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator$OfLong;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<InElementT:Ljava/lang/Object;>(Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;Ljava/util/Spliterator$OfLong;>;IJ)Ljava/util/Spliterator$OfLong;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMapToDouble", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator$OfDouble;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<InElementT:Ljava/lang/Object;>(Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;Ljava/util/Spliterator$OfDouble;>;IJ)Ljava/util/Spliterator$OfDouble;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
