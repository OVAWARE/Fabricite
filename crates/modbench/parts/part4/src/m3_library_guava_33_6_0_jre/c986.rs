#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/SortedSet"));
if s0i == 0 { pc = 28; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/SortedSet")?;
s0a = rt.init("com/google/common/collect/SortedIterables").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c986::m2, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
pc = 50; continue 'run;
}
28 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/SortedIterable"));
if s0i == 0 { pc = 48; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/SortedIterable")?;
s0a = rt.invoke(Call::Interface, "com/google/common/collect/SortedIterable", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 50; continue 'run;
}
48 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
50 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Comparator", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/SortedSet", "comparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.init("com/google/common/collect/Ordering").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c911::m0, &[]))?.r();
l1a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/SortedIterables",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasSameComparator", descriptor: "(Ljava/util/Comparator;Ljava/lang/Iterable;)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Comparator<*>;Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "comparator", descriptor: "(Ljava/util/SortedSet;)Ljava/util/Comparator;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/SortedSet<TE;>;)Ljava/util/Comparator<-TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
