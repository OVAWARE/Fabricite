#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 29; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s1a.clone())])?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
pc = 5; continue 'run;
}
29 => {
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
let mut s1i: i32 = 0i32;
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
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/floats/FloatConsumer"));
if s1i == 0 { pc = 20; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
pc = 31; continue 'run;
}
20 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", Target::Outside { call: Call::Interface, owner: "java/util/function/DoubleConsumer", name: "accept", descriptor: "(D)V" }, vec![Value::R(s1a.clone())]);
pc = 31; continue 'run;
}
31 => {
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = i32::from(rt.instance_of(&s1a, "it/unimi/dsi/fastutil/floats/FloatConsumer"));
if s1i == 0 { pc = 15; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
pc = 26; continue 'run;
}
15 => {
s1a = l1a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", Target::Outside { call: Call::Interface, owner: "java/util/function/Consumer", name: "accept", descriptor: "(Ljava/lang/Object;)V" }, vec![Value::R(s1a.clone())]);
pc = 26; continue 'run;
}
26 => {
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 31; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Argument must be nonnegative: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
s0i = l1i;
l2i = s0i;
pc = 33; continue 'run;
}
33 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 59; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 59; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s0a.clone())])?.f();
pc = 33; continue 'run;
}
59 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "next", "()Ljava/lang/Float;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/PrimitiveIterator"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "nextFloat", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Float;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/DoubleConsumer;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/lang/Float;>;)V"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "skip", descriptor: "(I)I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/util/PrimitiveIterator<Ljava/lang/Float;Lit/unimi/dsi/fastutil/floats/FloatConsumer;>;"), annotations: &[] },
    record: &[],
};
