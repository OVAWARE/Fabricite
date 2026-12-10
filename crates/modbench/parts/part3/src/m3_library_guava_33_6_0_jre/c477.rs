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
s1a = l1a.clone();
rt.put_field("com/google/common/collect/FluentIterable$2", "val$inputs", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c480::m0, &[Value::R(s0a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/FluentIterable$2", "val$inputs", "Ljava/lang/Iterable;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "java/lang/Iterable", name: "iterator", descriptor: "()Ljava/util/Iterator;" }, vec![]);
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m38"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m25"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/FluentIterable$2",
    super_name: "com/google/common/collect/FluentIterable",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Iterable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$inputs", descriptor: "Ljava/lang/Iterable;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/FluentIterable<TT;>;"), annotations: &[] },
    record: &[],
};
