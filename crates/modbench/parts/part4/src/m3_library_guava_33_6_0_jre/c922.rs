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
s1a = l1a.clone();
rt.put_field("com/google/common/collect/RegularContiguousSet$2", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c332::m0"), &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet$2", "this$0", "Lcom/google/common/collect/RegularContiguousSet;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet", "first", "()Ljava/lang/Comparable;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/RegularContiguousSet$2", "first", &s0a, Value::R(s1a.clone()))?;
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/RegularContiguousSet$2", "first", "Ljava/lang/Comparable;", &s1a)?.r();
s0i = rt.init("com/google/common/collect/RegularContiguousSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c925::m31, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = None;
pc = 26; continue 'run;
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet$2", "this$0", "Lcom/google/common/collect/RegularContiguousSet;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/RegularContiguousSet", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "previous", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/RegularContiguousSet$2", "computeNext", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/RegularContiguousSet$2",
    super_name: "com/google/common/collect/AbstractSequentialIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/RegularContiguousSet;Ljava/lang/Comparable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(TC;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "first", descriptor: "Ljava/lang/Comparable;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("TC;"), annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/RegularContiguousSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/AbstractSequentialIterator<TC;>;"), annotations: &[] },
    record: &[],
};
