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
s0a = rt.init("it/unimi/dsi/fastutil/ints/IntComparators").and_then(|()| rt.enter(crate::m11_library_fastutil::c7368::m1, &[Value::R(s0a.clone())]))?.r();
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
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "compare", "(II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
s0a = rt.make_lambda("it/unimi/dsi/fastutil/ints/IntComparator", "compare", "(II)I", Target::Mod { code: crate::m11_library_fastutil::c7363::m18, descriptor: "(Lit/unimi/dsi/fastutil/ints/IntComparator;II)I", is_static: false }, vec![Value::R(s0a.clone()), Value::R(s1a.clone())]);
s0a = rt.check_cast(s0a.take(), "java/io/Serializable")?;
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/ints/IntComparator")?;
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntComparator"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/ints/IntComparator")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "thenComparing", "(Lit/unimi/dsi/fastutil/ints/IntComparator;)Lit/unimi/dsi/fastutil/ints/IntComparator;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "reversed", "()Lit/unimi/dsi/fastutil/ints/IntComparator;", &[Value::R(s0a.clone())])?.r();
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
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/lang/Integer")?;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "compare", "(Ljava/lang/Integer;Ljava/lang/Integer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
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
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "compare", "(II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
l4i = s0i;
s0i = l4i;
if s0i != 0 { pc = 26; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l3i;
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/ints/IntComparator", "compare", "(II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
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
    name: "it/unimi/dsi/fastutil/ints/IntComparator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Comparator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "compare", descriptor: "(II)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Integer;Ljava/lang/Integer;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntComparator;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "thenComparing", descriptor: "(Ljava/util/Comparator;)Ljava/util/Comparator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Integer;>;)Ljava/util/Comparator<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TU;>;)Lit/unimi/dsi/fastutil/ints/IntComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparing", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U::Ljava/lang/Comparable<-TU;>;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TU;>;Ljava/util/Comparator<-TU;>;)Lit/unimi/dsi/fastutil/ints/IntComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "comparingInt", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingLong", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "comparingDouble", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reversed", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "$deserializeLambda$", descriptor: "(Ljava/lang/invoke/SerializedLambda;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingDouble$4ab3f26c$1", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2DoubleFunction;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingLong$8c6cda96$1", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2LongFunction;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparingInt$c94ca11c$1", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2IntFunction;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$942f8bdc$1", descriptor: "(Ljava/util/Comparator;Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$comparing$ee768883$1", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$thenComparing$931d6fed$1", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntComparator;II)I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/FunctionalInterface;"],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/Comparator<Ljava/lang/Integer;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/FunctionalInterface;", values: &[] }] },
    record: &[],
};
