#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/Iterables$7", "val$iterable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/collect/Iterables$7", "val$limitSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c480::m0"), &[Value::R(s0a.clone())])?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterables$7", "val$iterable", "Ljava/lang/Iterable;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/Iterables$7", "val$limitSize", "I", &s1a)?.i();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c679::m46, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterables$7", "val$iterable", "Ljava/lang/Iterable;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/Streams").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1046::m0, &[Value::R(s0a.clone())]))?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/Iterables$7", "val$limitSize", "I", &s1a)?.i();
s1j = s1i as i64;
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "limit", "(J)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::J(s1j)])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "spliterator", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Iterables$7",
    super_name: "com/google/common/collect/FluentIterable",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Iterable;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Spliterator<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$iterable", descriptor: "Ljava/lang/Iterable;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$limitSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] },
    record: &[],
};
