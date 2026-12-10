#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5i = args.get(5).map_or(0i32, |value| value.i());
    l6j = args.get(6).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "from", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "function", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "factory", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l5i;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "characteristics", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1j = l6j;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", &s0a, Value::J(s1j))?;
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
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
if s0a.is_none() { pc = 43; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Spliterator", "tryAdvance", "(Ljava/util/function/Consumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0j = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", "J", &s0a)?.j();
s1j = 9223372036854775807i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 41; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", "J", &s1a)?.j();
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", &s0a, Value::J(s1j))?;
pc = 41; continue 'run;
}
41 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
43 => {
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "from", "Ljava/util/Spliterator;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m7_library_guava_33_6_0_jre::c371::m7, descriptor: "(Ljava/lang/Object;)V", is_static: false }, vec![Value::R(s1a.clone())]);
s0i = rt.invoke(Call::Interface, "java/util/Spliterator", "tryAdvance", "(Ljava/util/function/Consumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 0; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
if s0a.is_none() { pc = 22; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Interface, "java/util/Spliterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "from", "Ljava/util/Spliterator;", &s0a)?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m7_library_guava_33_6_0_jre::c371::m6, descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)V", is_static: false }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
rt.invoke(Call::Interface, "java/util/Spliterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1j = 0i64;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", &s0a, Value::J(s1j))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3j: i64 = 0i64;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "from", "Ljava/util/Spliterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Spliterator", "trySplit", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 86; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "characteristics", "I", &s0a)?.i();
s1i = -65i32;
s0i = s0i & s1i;
l2i = s0i;
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimateSize", "()J", &[Value::R(s0a.clone())])?.j();
l3j = s0j;
s0j = l3j;
s1j = 9223372036854775807i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 56; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0j = l3j;
s1j = 2i64;
s0j = rt.ldiv(s0j, s1j)?;
l3j = s0j;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", "J", &s1a)?.j();
s2j = l3j;
s1j = s1j.wrapping_sub(s2j);
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "characteristics", &s0a, Value::I(s1i))?;
pc = 56; continue 'run;
}
56 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "factory", "Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s1a)?.r();
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "function", "Ljava/util/function/Function;", &s3a)?.r();
s4i = l2i;
s5j = l3j;
s0a = rt.invoke(Call::Interface, "com/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory", "newFlatMapSpliterator", "(Ljava/util/Spliterator;Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i), Value::J(s5j)])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
86 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
if s0a.is_none() { pc = 105; continue 'run; }
pc = 93; continue 'run;
}
93 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
105 => {
s0a = None;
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
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s0a)?.r();
if s0a.is_none() { pc = 27; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1j = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", "J", &s1a)?.j();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", "Ljava/util/Spliterator;", &s2a)?.r();
s2j = rt.invoke(Call::Interface, "java/util/Spliterator", "estimateSize", "()J", &[Value::R(s2a.clone())])?.j();
s1j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s1j), Value::J(s2j)])?.j();
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", &s0a, Value::J(s1j))?;
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0j = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "estimatedSize", "J", &s0a)?.j();
s1j = 0i64;
s0j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "characteristics", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "function", "Ljava/util/function/Function;", &s0a)?.r();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Spliterator")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 25; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l3a.clone();
s1a = l1a.clone();
rt.invoke(Call::Interface, "java/util/Spliterator", "forEachRemaining", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "function", "Ljava/util/function/Function;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Spliterator")?;
rt.put_field("com/google/common/collect/CollectSpliterators$FlatMapSpliterator", "prefix", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/CollectSpliterators$FlatMapSpliterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Spliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Spliterator;Ljava/util/Spliterator;Ljava/util/function/Function;Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory;IJ)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TOutSpliteratorT;Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;TOutSpliteratorT;>;Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory<TInElementT;TOutSpliteratorT;>;IJ)V"), annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TOutElementT;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TOutElementT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TOutSpliteratorT;"), annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$forEachRemaining$0", descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$tryAdvance$0", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "prefix", descriptor: "Ljava/util/Spliterator;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("TOutSpliteratorT;"), annotations: &[] } }, FieldInfo { name: "from", descriptor: "Ljava/util/Spliterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/Spliterator<TInElementT;>;"), annotations: &[] } }, FieldInfo { name: "function", descriptor: "Ljava/util/function/Function;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Ljava/util/function/Function<-TInElementT;TOutSpliteratorT;>;"), annotations: &[] } }, FieldInfo { name: "factory", descriptor: "Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory<TInElementT;TOutSpliteratorT;>;"), annotations: &[] } }, FieldInfo { name: "characteristics", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "estimatedSize", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<InElementT:Ljava/lang/Object;OutElementT:Ljava/lang/Object;OutSpliteratorT::Ljava/util/Spliterator<TOutElementT;>;>Ljava/lang/Object;Ljava/util/Spliterator<TOutElementT;>;"), annotations: &[] },
    record: &[],
};
