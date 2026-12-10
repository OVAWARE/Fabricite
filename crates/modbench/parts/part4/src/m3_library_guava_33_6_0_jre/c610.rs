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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableRangeSet$SerializedForm", "ranges", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$SerializedForm", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
14 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableRangeSet$SerializedForm", "ranges", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c918::m13, &[]))?.r();
s1a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m2, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = rt.init("com/google/common/collect/ImmutableRangeSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m3, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = rt.new_object("com/google/common/collect/ImmutableRangeSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableRangeSet$SerializedForm", "ranges", "Lcom/google/common/collect/ImmutableList;", &s2a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c611::m7, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableRangeSet$SerializedForm",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ranges", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/ImmutableList<Lcom/google/common/collect/Range<TC;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable;>Ljava/lang/Object;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
