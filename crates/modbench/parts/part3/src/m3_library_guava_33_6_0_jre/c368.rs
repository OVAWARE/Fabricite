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
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$predicate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", "Ljava/util/Spliterator;", &s0a)?.r();
s1a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Spliterator", "tryAdvance", "(Ljava/util/function/Consumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", "Ljava/lang/Object;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c904::m0"), &[Value::R(s0a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$predicate", "Ljava/util/function/Predicate;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l1a.clone();
s1a = l2a.clone();
match rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = 1i32;
l3i = s0i;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", &s0a, Value::R(s1a.clone()))?;
s0i = l3i;
return Ok(Value::I(s0i));
}
50 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", &s0a, Value::R(s1a.clone()))?;
pc = 68; continue 'run;
}
58 => {
l4a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$1Splitr", "holder", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
pc = 0; continue 'run;
}
71 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 58; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", "Ljava/util/Spliterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Spliterator", "trySplit", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
pc = 26; continue 'run;
}
18 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$predicate", "Ljava/util/function/Predicate;", &s1a)?.r();
s0a = rt.init("com/google/common/collect/CollectSpliterators").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c377::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
pc = 26; continue 'run;
}
26 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", "Ljava/util/Spliterator;", &s0a)?.r();
s0j = rt.invoke(Call::Interface, "java/util/Spliterator", "estimateSize", "()J", &[Value::R(s0a.clone())])?.j();
s1j = 2i64;
s0j = rt.ldiv(s0j, s1j)?;
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", "Ljava/util/Spliterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Spliterator", "getComparator", "()Ljava/util/Comparator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$1Splitr", "val$fromSpliterator", "Ljava/util/Spliterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/util/Spliterator", "characteristics", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 277i32;
s0i = s0i & s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/CollectSpliterators$1Splitr",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Spliterator", "java/util/function/Consumer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Predicate;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Spliterator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getComparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Comparator<-TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "holder", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("TT;"), annotations: &[] } }, FieldInfo { name: "val$fromSpliterator", descriptor: "Ljava/util/Spliterator;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$predicate", descriptor: "Ljava/util/function/Predicate;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Ljava/util/Spliterator<TT;>;Ljava/util/function/Consumer<TT;>;"), annotations: &[] },
    record: &[],
};
