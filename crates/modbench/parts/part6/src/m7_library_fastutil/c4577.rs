#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", Target::Outside { call: Call::Interface, owner: "java/util/function/DoubleConsumer", name: "accept", descriptor: "(D)V" }, vec![Value::R(s1a.clone())]);
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "tryAdvance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", Target::Outside { call: Call::Interface, owner: "java/util/function/DoubleConsumer", name: "accept", descriptor: "(D)V" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "forEachRemaining", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "estimateSize", "()J", &[Value::R(s0a.clone())])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "characteristics", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s1j = l1j;
s0j = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "skip", "(J)J", &[Value::R(s0a.clone()), Value::J(s1j)])?.j();
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "spliterator", "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatSpliterator", "trySplit", "()Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m7_library_fastutil::c4577::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "trySplit", "()Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/util/function/DoubleConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/function/DoubleConsumer")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "trySplit", "()Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper", "trySplit", "()Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/doubles/DoubleSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/DoubleConsumer;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/DoubleConsumer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "estimateSize", descriptor: "()J", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfDouble;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfPrimitive;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "spliterator", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
