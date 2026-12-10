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
s0a = rt.init("it/unimi/dsi/fastutil/bytes/ByteComparators").and_then(|()| rt.enter(crate::m11_library_fastutil::c1555::m1, &[Value::R(s0a.clone())]))?.r();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", Target::Mod { code: crate::m11_library_fastutil::c1550::m18, descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteComparator;BB)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.check_cast(s0a.take(), "java/io/Serializable")?;
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/bytes/ByteComparator")?;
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/bytes/ByteComparator"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/bytes/ByteComparator")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "thenComparing", "(Lit/unimi/dsi/fastutil/bytes/ByteComparator;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "reversed", "()Lit/unimi/dsi/fastutil/bytes/ByteComparator;", &[Value::R(s0a.clone())])?.r();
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
s1a = rt.check_cast(s1a.take(), "java/lang/Byte")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Byte")?;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(Ljava/lang/Byte;Ljava/lang/Byte;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
l4i = s0i;
s0i = l4i;
if s0i != 0 { pc = 26; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteComparator", "compare", "(BB)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
pc = 28; continue 'run;
}
26 => {
s0i = l4i;
pc = 28; continue 'run;
}
28 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/bytes/ByteComparator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "compare", descriptor: "(BB)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Byte;Ljava/lang/Byte;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteComparator;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Byte;>;)Ljava/util/Comparator<Ljava/lang/Byte;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<+TU;>;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction<+TU;>;Ljava/util/Comparator<-TU;>;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparingInt", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingLong", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2LongFunction;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingDouble", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2DoubleFunction;)Lit/unimi/dsi/fastutil/bytes/ByteComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "$deserializeLambda$", descriptor: "(Ljava/lang/invoke/SerializedLambda;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingDouble$3d98a16a$1", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2DoubleFunction;BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingLong$56933f54$1", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2LongFunction;BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingInt$eb9931ae$1", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2IntFunction;BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$96e806e$1", descriptor: "(Ljava/util/Comparator;Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$905656c1$1", descriptor: "(Lit/unimi/dsi/fastutil/bytes/Byte2ObjectFunction;BB)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$thenComparing$6e387fbf$1", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteComparator;BB)I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/Comparator<Ljava/lang/Byte;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
