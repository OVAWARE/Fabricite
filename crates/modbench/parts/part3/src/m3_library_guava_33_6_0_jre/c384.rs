#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/Collection", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
13 => {
l2a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 13; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NullPointerException") { s0a = Some(thrown.0); pc = 13; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 35; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
35 => {
pc = 7; continue 'run;
}
38 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.init("com/google/common/collect/Collections2").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c384::m7, &[Value::I(s0i)]))?.r();
s1i = 91i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l1a = s0a.take();
s0i = 1i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 80; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0i = l2i;
if s0i != 0 { pc = 52; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 52; continue 'run;
}
52 => {
s0i = 0i32;
l2i = s0i;
s0a = l4a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 70; continue 'run; }
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s1a = Some(rt.intern("(this Collection)"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 77; continue 'run;
}
70 => {
s0a = l1a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 77; continue 'run;
}
77 => {
pc = 24; continue 'run;
}
80 => {
s0a = l1a.clone();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1a = Some(rt.intern("size"));
s0i = rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c366::m1, &[Value::I(s0i), Value::R(s1a.clone())]))?.i();
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2i = l0i;
s2j = s2i as i64;
s3j = 8i64;
s2j = s2j.wrapping_mul(s3j);
s3j = 1073741824i64;
s2j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s2j), Value::J(s3j)])?.j();
s2i = s2j as i32;
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Collections2",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "filter", descriptor: "(Ljava/util/Collection;Lcom/google/common/base/Predicate;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<TE;>;Lcom/google/common/base/Predicate<-TE;>;)Ljava/util/Collection<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "safeContains", descriptor: "(Ljava/util/Collection;Ljava/lang/Object;)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "safeRemove", descriptor: "(Ljava/util/Collection;Ljava/lang/Object;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<*>;Ljava/lang/Object;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Ljava/util/Collection;Lcom/google/common/base/Function;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;T:Ljava/lang/Object;>(Ljava/util/Collection<TF;>;Lcom/google/common/base/Function<-TF;TT;>;)Ljava/util/Collection<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "containsAllImpl", descriptor: "(Ljava/util/Collection;Ljava/util/Collection;)Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<*>;Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "toStringImpl", descriptor: "(Ljava/util/Collection;)Ljava/lang/String;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "newStringBuilderForCollection", descriptor: "(I)Ljava/lang/StringBuilder;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orderedPermutations", descriptor: "(Ljava/lang/Iterable;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E::Ljava/lang/Comparable<-TE;>;>(Ljava/lang/Iterable<TE;>;)Ljava/util/Collection<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderedPermutations", descriptor: "(Ljava/lang/Iterable;Ljava/util/Comparator;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/lang/Iterable<TE;>;Ljava/util/Comparator<-TE;>;)Ljava/util/Collection<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "permutations", descriptor: "(Ljava/util/Collection;)Ljava/util/Collection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/Collection<TE;>;)Ljava/util/Collection<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPermutation", descriptor: "(Ljava/util/List;Ljava/util/List;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<*>;Ljava/util/List<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "(Ljava/util/List;Ljava/util/List;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
