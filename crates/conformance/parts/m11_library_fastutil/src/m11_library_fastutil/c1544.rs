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
s0a = rt.enter(crate::m11_library_fastutil::c1583::m1, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "iterator", "()Lit/unimi/dsi/fastutil/bytes/ByteIterator;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1j = rt.init("it/unimi/dsi/fastutil/Size64").and_then(|()| rt.enter(crate::m11_library_fastutil::c24::m2, &[Value::R(s1a.clone())]))?.j();
s2i = 320i32;
s0a = rt.init("it/unimi/dsi/fastutil/bytes/ByteSpliterators").and_then(|()| rt.enter(crate::m11_library_fastutil::c1681::m18, &[Value::R(s0a.clone()), Value::J(s1j), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m11_library_fastutil::c1583::m3, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "add", "(B)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Byte")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "contains", "(B)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Byte")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "rem", "(B)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/bytes/BytePredicate"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/bytes/BytePredicate")?;
pc = 21; continue 'run;
}
15 => {
s1a = l1a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/BytePredicate", "test", "(B)Z", Target::Mod { code: crate::m11_library_fastutil::c1544::m27, descriptor: "(Ljava/util/function/Predicate;B)Z", is_static: true }, vec![Value::R(s1a.clone())]);
pc = 21; continue 'run;
}
21 => {
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "removeIf", "(Lit/unimi/dsi/fastutil/bytes/BytePredicate;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "iterator", "()Lit/unimi/dsi/fastutil/bytes/ByteIterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 14; continue 'run;
}
14 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteIterator", "nextByte", "()B", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/BytePredicate", "test", "(B)Z", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 14; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l3a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteIterator", "remove", "()V", &[Value::R(s0a.clone())])?;
s0i = 1i32;
l2i = s0i;
pc = 14; continue 'run;
}
49 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/bytes/BytePredicate"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/bytes/BytePredicate")?;
pc = 26; continue 'run;
}
15 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/BytePredicate", "test", "(B)Z", Target::Outside { call: Call::Interface, owner: "java/util/function/IntPredicate", name: "test", descriptor: "(I)Z" }, vec![Value::R(s1a.clone())]);
pc = 26; continue 'run;
}
26 => {
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "removeIf", "(Lit/unimi/dsi/fastutil/bytes/BytePredicate;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/util/Collection", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "intSpliterator", "()Lit/unimi/dsi/fastutil/ints/IntSpliterator;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Static, "java/util/stream/StreamSupport", "intStream", "(Ljava/util/Spliterator$OfInt;Z)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Special, "java/util/Collection", "parallelStream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "intSpliterator", "()Lit/unimi/dsi/fastutil/ints/IntSpliterator;", &[Value::R(s0a.clone())])?.r();
s1i = 1i32;
s0a = rt.invoke(Call::Static, "java/util/stream/StreamSupport", "intStream", "(Ljava/util/Spliterator$OfInt;Z)Ljava/util/stream/IntStream;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteCollection", "spliterator", "()Lit/unimi/dsi/fastutil/bytes/ByteSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s1i = rt.init("it/unimi/dsi/fastutil/SafeMath").and_then(|()| rt.enter(crate::m11_library_fastutil::c23::m2, &[Value::I(s1i)]))?.i();
s1a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/bytes/ByteCollection",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Collection", "it/unimi/dsi/fastutil/bytes/ByteIterable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/bytes/ByteIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "intIterator", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntIterator;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/bytes/ByteSpliterator;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "intSpliterator", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntSpliterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(B)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(B)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rem", descriptor: "(B)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Byte;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toByteArray", descriptor: "()[B", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toByteArray", descriptor: "([B)[B", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toArray", descriptor: "([B)[B", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteCollection;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAll", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteCollection;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteCollection;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Ljava/util/function/Predicate;)Z", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Predicate<-Ljava/lang/Byte;>;)Z"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Lit/unimi/dsi/fastutil/bytes/BytePredicate;)Z", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeIf", descriptor: "(Ljava/util/function/IntPredicate;)Z", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteCollection;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Ljava/lang/Byte;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "intStream", descriptor: "()Ljava/util/stream/IntStream;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelStream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Ljava/lang/Byte;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "intParallelStream", descriptor: "()Ljava/util/stream/IntStream;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$removeIf$0", descriptor: "(Ljava/util/function/Predicate;B)Z", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/Collection<Ljava/lang/Byte;>;Lit/unimi/dsi/fastutil/bytes/ByteIterable;"), annotations: &[] },
    record: &[],
};
