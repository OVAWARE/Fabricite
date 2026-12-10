#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2j = args.get(2).map_or(0i64, |value| value.j());
    l4i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/ImmutableSortedSet$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1j = l2j;
s2i = l4i;
rt.invoke(Call::Special, "java/util/Spliterators$AbstractSpliterator", "<init>", "(JI)V", &[Value::R(s0a.clone()), Value::J(s1j), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$1", "this$0", "Lcom/google/common/collect/ImmutableSortedSet;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedSet", "iterator", "()Lcom/google/common/collect/UnmodifiableIterator;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableSortedSet$1", "iterator", &s0a, Value::R(s1a.clone()))?;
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$1", "iterator", "Lcom/google/common/collect/UnmodifiableIterator;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 25; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSortedSet$1", "iterator", "Lcom/google/common/collect/UnmodifiableIterator;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/UnmodifiableIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
25 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet$1", "this$0", "Lcom/google/common/collect/ImmutableSortedSet;", &s0a)?.r();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedSet", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSortedSet$1",
    super_name: "java/util/Spliterators$AbstractSpliterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableSortedSet;JI)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getComparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Comparator<-TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "iterator", descriptor: "Lcom/google/common/collect/UnmodifiableIterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/collect/UnmodifiableIterator<TE;>;"), annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/ImmutableSortedSet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/util/Spliterators$AbstractSpliterator<TE;>;"), annotations: &[] },
    record: &[],
};
