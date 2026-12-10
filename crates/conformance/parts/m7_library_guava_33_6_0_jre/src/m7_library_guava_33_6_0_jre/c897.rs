#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/Multisets$ImmutableEntry")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m7_library_guava_33_6_0_jre::c893::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Multiset"));
if s0i == 0 { pc = 123; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 59; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Interface, "java/util/Set", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 61; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
61 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 73; continue 'run;
}
73 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 121; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Multiset$Entry")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getElement", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset", "count", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s1a = l4a.clone();
s1i = rt.invoke(Call::Interface, "com/google/common/collect/Multiset$Entry", "getCount", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 118; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
118 => {
pc = 73; continue 'run;
}
121 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
123 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Multisets",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toMultiset", descriptor: "(Ljava/util/function/Function;Ljava/util/function/ToIntFunction;Ljava/util/function/Supplier;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;E:Ljava/lang/Object;M::Lcom/google/common/collect/Multiset<TE;>;>(Ljava/util/function/Function<-TT;TE;>;Ljava/util/function/ToIntFunction<-TT;>;Ljava/util/function/Supplier<TM;>;)Ljava/util/stream/Collector<TT;*TM;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiableMultiset", descriptor: "(Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<+TE;>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiableMultiset", descriptor: "(Lcom/google/common/collect/ImmutableMultiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/ImmutableMultiset<TE;>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "unmodifiableSortedMultiset", descriptor: "(Lcom/google/common/collect/SortedMultiset;)Lcom/google/common/collect/SortedMultiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/SortedMultiset<TE;>;)Lcom/google/common/collect/SortedMultiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "immutableEntry", descriptor: "(Ljava/lang/Object;I)Lcom/google/common/collect/Multiset$Entry;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(TE;I)Lcom/google/common/collect/Multiset$Entry<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/base/Predicate;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Lcom/google/common/base/Predicate<-TE;>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "inferDistinctElements", descriptor: "(Ljava/lang/Iterable;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/lang/Iterable<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "union", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<+TE;>;Lcom/google/common/collect/Multiset<+TE;>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "intersection", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Lcom/google/common/collect/Multiset<*>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sum", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<+TE;>;Lcom/google/common/collect/Multiset<+TE;>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "difference", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/Multiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Lcom/google/common/collect/Multiset<*>;)Lcom/google/common/collect/Multiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsOccurrences", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/common/collect/Multiset<*>;Lcom/google/common/collect/Multiset<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainOccurrences", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/common/collect/Multiset<*>;Lcom/google/common/collect/Multiset<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainOccurrencesImpl", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Lcom/google/common/collect/Multiset<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeOccurrences", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/lang/Iterable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/common/collect/Multiset<*>;Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeOccurrences", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Lcom/google/common/collect/Multiset<*>;Lcom/google/common/collect/Multiset<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "equalsImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/lang/Object;)Z", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/google/common/collect/Multiset<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAllImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/util/Collection;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Ljava/util/Collection<+TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAllImpl", descriptor: "(Lcom/google/common/collect/Multiset;Lcom/google/common/collect/Multiset;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Lcom/google/common/collect/Multiset<+TE;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAllImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/util/Collection;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/google/common/collect/Multiset<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainAllImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/util/Collection;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/google/common/collect/Multiset<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "setCountImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/lang/Object;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;TE;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "setCountImpl", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/lang/Object;II)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;TE;II)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "elementIterator", descriptor: "(Ljava/util/Iterator;)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Iterator<Lcom/google/common/collect/Multiset$Entry<TE;>;>;)Ljava/util/Iterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "iteratorImpl", descriptor: "(Lcom/google/common/collect/Multiset;)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;)Ljava/util/Iterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliteratorImpl", descriptor: "(Lcom/google/common/collect/Multiset;)Ljava/util/Spliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;)Ljava/util/Spliterator<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "linearTimeSizeImpl", descriptor: "(Lcom/google/common/collect/Multiset;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Lcom/google/common/collect/Multiset<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "copyHighestCountFirst", descriptor: "(Lcom/google/common/collect/Multiset;)Lcom/google/common/collect/ImmutableMultiset;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;)Lcom/google/common/collect/ImmutableMultiset<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$spliteratorImpl$0", descriptor: "(Lcom/google/common/collect/Multiset$Entry;)Ljava/util/Spliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
