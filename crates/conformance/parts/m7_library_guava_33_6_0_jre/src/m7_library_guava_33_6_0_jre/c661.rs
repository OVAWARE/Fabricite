#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c679::m13, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/collect/Iterables").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c661::m16, &[Value::R(s0a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
pc = 23; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/Lists").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c722::m4, &[Value::R(s0a.clone())]))?.r();
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Iterables",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiableIterable", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiableIterable", descriptor: "(Lcom/google/common/collect/ImmutableCollection;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/ImmutableCollection<TE;>;)Ljava/lang/Iterable<TE;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "size", descriptor: "(Ljava/lang/Iterable;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/lang/Iterable;Ljava/util/Collection;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Ljava/lang/Iterable;Ljava/util/Collection;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "removeFirstMatching", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "elementsEqual", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOnlyElement", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Object;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getOnlyElement", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Class;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Class<TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/lang/Iterable;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/lang/Iterable;)[Ljava/lang/Object;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/lang/Iterable<*>;)[Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "castOrCopyToCollection", descriptor: "(Ljava/lang/Iterable;)Ljava/util/Collection;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<TE;>;)Ljava/util/Collection<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Collection;Ljava/lang/Iterable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<TT;>;Ljava/lang/Iterable<+TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "frequency", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;Ljava/lang/Object;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "cycle", descriptor: "([Ljava/lang/Object;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([TT;)Ljava/lang/Iterable<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;Ljava/lang/Iterable<+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/lang/Iterable<+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/lang/Iterable<+TT;>;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "partition", descriptor: "(Ljava/lang/Iterable;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;I)Ljava/lang/Iterable<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "paddedPartition", descriptor: "(Ljava/lang/Iterable;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;I)Ljava/lang/Iterable<Ljava/util/List<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Class;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<*>;Ljava/lang/Class<TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "any", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "all", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "find", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "find", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;Lcom/google/common/base/Predicate<-TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "tryFind", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)Lcom/google/common/base/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Predicate;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;Lcom/google/common/base/Predicate<-TT;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Ljava/lang/Iterable;Lcom/google/common/base/Function;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;T:Ljava/lang/Object;>(Ljava/lang/Iterable<TF;>;Lcom/google/common/base/Function<-TF;+TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Iterable;I)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;I)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Iterable;ILjava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;ITT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getFirst", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLast", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLast", descriptor: "(Ljava/lang/Iterable;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+TT;>;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getLastInNonemptyList", descriptor: "(Ljava/util/List;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/List<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(Ljava/lang/Iterable;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;I)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "limit", descriptor: "(Ljava/lang/Iterable;I)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;I)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "consumingIterable", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "(Ljava/lang/Iterable;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeSorted", descriptor: "(Ljava/lang/Iterable;Ljava/util/Comparator;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/lang/Iterable<+TT;>;>;Ljava/util/Comparator<-TT;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
