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
rt.put_field("com/google/common/collect/EmptyContiguousSet$SerializedForm", "domain", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/EmptyContiguousSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/EmptyContiguousSet$SerializedForm", "domain", "Lcom/google/common/collect/DiscreteDomain;", &s2a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c442::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c441::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/EmptyContiguousSet$SerializedForm",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/DiscreteDomain;Lcom/google/common/collect/EmptyContiguousSet$1;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "domain", descriptor: "Lcom/google/common/collect/DiscreteDomain;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/DiscreteDomain<TC;>;"), annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;", "Lcom/google/common/annotations/J2ktIncompatible;"],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable;>Ljava/lang/Object;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
