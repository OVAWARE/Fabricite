#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/base/Predicates$InstanceOfPredicate")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m3_library_guava_33_6_0_jre::c123::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/base/Predicates",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "alwaysTrue", descriptor: "()Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "alwaysFalse", descriptor: "()Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isNull", descriptor: "()Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "notNull", descriptor: "()Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "not", descriptor: "(Lcom/google/common/base/Predicate;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Predicate<TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/base/Predicate<-TT;>;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "([Lcom/google/common/base/Predicate;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Lcom/google/common/base/Predicate<-TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/google/common/base/Predicate;Lcom/google/common/base/Predicate;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Predicate<-TT;>;Lcom/google/common/base/Predicate<-TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/base/Predicate<-TT;>;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "([Lcom/google/common/base/Predicate;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Lcom/google/common/base/Predicate<-TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "or", descriptor: "(Lcom/google/common/base/Predicate;Lcom/google/common/base/Predicate;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Predicate<-TT;>;Lcom/google/common/base/Predicate<-TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equalTo", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "instanceOf", descriptor: "(Ljava/lang/Class;)Lcom/google/common/base/Predicate;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<*>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subtypeOf", descriptor: "(Ljava/lang/Class;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Lcom/google/common/base/Predicate<Ljava/lang/Class<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "in", descriptor: "(Ljava/util/Collection;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<+TT;>;)Lcom/google/common/base/Predicate<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compose", descriptor: "(Lcom/google/common/base/Predicate;Lcom/google/common/base/Function;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;>(Lcom/google/common/base/Predicate<TB;>;Lcom/google/common/base/Function<TA;+TB;>;)Lcom/google/common/base/Predicate<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsPattern", descriptor: "(Ljava/lang/String;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;)Lcom/google/common/base/Predicate<Ljava/lang/CharSequence;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/util/regex/Pattern;)Lcom/google/common/base/Predicate;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/regex/Pattern;)Lcom/google/common/base/Predicate<Ljava/lang/CharSequence;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toStringHelper", descriptor: "(Ljava/lang/String;Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/String;Ljava/lang/Iterable<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "(Lcom/google/common/base/Predicate;Lcom/google/common/base/Predicate;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Predicate<-TT;>;Lcom/google/common/base/Predicate<-TT;>;)Ljava/util/List<Lcom/google/common/base/Predicate<-TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "defensiveCopy", descriptor: "([Ljava/lang/Object;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: Some("<T:Ljava/lang/Object;>([TT;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "defensiveCopy", descriptor: "(Ljava/lang/Iterable;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)Ljava/util/List<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$800", descriptor: "(Ljava/lang/String;Ljava/lang/Iterable;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
