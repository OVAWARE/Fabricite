#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = i32::from(rt.instance_of(&s1a, "java/util/function/DoubleConsumer"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/function/DoubleConsumer")?;
pc = 26; continue 'run;
}
15 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/DoubleConsumer", "accept", "(D)V", Target::Outside { call: Call::Interface, owner: "java/util/function/Consumer", name: "accept", descriptor: "(Ljava/lang/Object;)V" }, vec![Value::R(s1a.clone())]);
pc = 26; continue 'run;
}
26 => {
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "tryAdvance", "(Ljava/util/function/DoubleConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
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
s1i = i32::from(rt.instance_of(&s1a, "java/util/function/DoubleConsumer"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/function/DoubleConsumer")?;
pc = 26; continue 'run;
}
15 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/DoubleConsumer", "accept", "(D)V", Target::Outside { call: Call::Interface, owner: "java/util/function/Consumer", name: "accept", descriptor: "(Ljava/lang/Object;)V" }, vec![Value::R(s1a.clone())]);
pc = 26; continue 'run;
}
26 => {
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "forEachRemaining", "(Ljava/util/function/DoubleConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 33; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Argument must be nonnegative: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l1j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
33 => {
s0j = l1j;
l3j = s0j;
pc = 35; continue 'run;
}
35 => {
s0j = l3j;
{ let t0 = s0j; s0j = t0; s1j = t0; }
s2j = 1i64;
s1j = s1j.wrapping_sub(s2j);
l3j = s1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i == 0 { pc = 62; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/doubles/DoubleConsumer", "accept", "(D)V", Target::Mod { code: crate::m7_library_fastutil::c4569::m11, descriptor: "(D)V", is_static: true }, vec![]);
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "tryAdvance", "(Lit/unimi/dsi/fastutil/doubles/DoubleConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 62; continue 'run; }
pc = 59; continue 'run;
}
59 => {
pc = 35; continue 'run;
}
62 => {
s0j = l1j;
s1j = l3j;
s0j = s0j.wrapping_sub(s1j);
s1j = 1i64;
s0j = s0j.wrapping_sub(s1j);
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/doubles/DoubleSpliterator", "getComparator", "()Lit/unimi/dsi/fastutil/doubles/DoubleComparator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut s0a: Ref = None;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/doubles/DoubleSpliterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Spliterator$OfDouble"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/util/function/Consumer;)Z", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Double;>;)Z"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleConsumer;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Double;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleConsumer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(J)J", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getComparator", descriptor: "()Lit/unimi/dsi/fastutil/doubles/DoubleComparator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfDouble;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator$OfPrimitive;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getComparator", descriptor: "()Ljava/util/Comparator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trySplit", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$skip$0", descriptor: "(D)V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
