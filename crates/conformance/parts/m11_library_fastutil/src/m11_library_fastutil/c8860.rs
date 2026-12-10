#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("it/unimi/dsi/fastutil/longs/LongComparators").and_then(|()| rt.enter(crate::m11_library_fastutil::c8865::m1, &[Value::R(s0a.clone())]))?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s2a = l2a.clone();
s2j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s2a.clone())])?.j();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "compare", "(JJ)I", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?.i();
return Ok(Value::I(s0i));
}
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
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.make_lambda("it/unimi/dsi/fastutil/longs/LongComparator", "compare", "(JJ)I", Target::Mod { code: crate::m11_library_fastutil::c8860::m18, descriptor: "(Lit/unimi/dsi/fastutil/longs/LongComparator;JJ)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.check_cast(s0a.take(), "java/io/Serializable")?;
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/longs/LongComparator")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/longs/LongComparator"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/longs/LongComparator")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "thenComparing", "(Lit/unimi/dsi/fastutil/longs/LongComparator;)Lit/unimi/dsi/fastutil/longs/LongComparator;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Special, "java/util/Comparator", "thenComparing", "(Ljava/util/Comparator;)Ljava/util/Comparator;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "reversed", "()Lit/unimi/dsi/fastutil/longs/LongComparator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Long")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Long")?;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "compare", "(Ljava/lang/Long;Ljava/lang/Long;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4j: i64 = 0i64;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2j = args.get(2).map_or(0i64, |value| value.j());
    l4j = args.get(3).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l2j;
s2j = l4j;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "compare", "(JJ)I", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?.i();
l6i = s0i;
s0i = l6i;
if s0i != 0 { pc = 28; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l1a.clone();
s1j = l2j;
s2j = l4j;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/longs/LongComparator", "compare", "(JJ)I", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?.i();
pc = 30; continue 'run;
}
28 => {
s0i = l6i;
pc = 30; continue 'run;
}
30 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/longs/LongComparator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "compare", descriptor: "(JJ)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Long;Ljava/lang/Long;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongComparator;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Long;>;)Ljava/util/Comparator<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<+TU;>;)Lit/unimi/dsi/fastutil/longs/LongComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction<+TU;>;Ljava/util/Comparator<-TU;>;)Lit/unimi/dsi/fastutil/longs/LongComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparingInt", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingLong", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2LongFunction;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingDouble", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2DoubleFunction;)Lit/unimi/dsi/fastutil/longs/LongComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "$deserializeLambda$", descriptor: "(Ljava/lang/invoke/SerializedLambda;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingDouble$7610a30a$1", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2DoubleFunction;JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingLong$320382f4$1", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2LongFunction;JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingInt$7c990de$1", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2IntFunction;JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$3b222d9e$1", descriptor: "(Ljava/util/Comparator;Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$d869261$1", descriptor: "(Lit/unimi/dsi/fastutil/longs/Long2ObjectFunction;JJ)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$thenComparing$3d6e68ef$1", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongComparator;JJ)I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/Comparator<Ljava/lang/Long;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
