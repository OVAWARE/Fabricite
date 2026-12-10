#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c1143::m0"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "NOT_READY", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "state", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "DONE", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "state", &s0a, Value::R(s1a.clone()))?;
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractIterator", "state", "Lcom/google/common/collect/AbstractIterator$State;", &s0a)?.r();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "FAILED", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 14; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0i = 1i32;
pc = 15; continue 'run;
}
14 => {
s0i = 0i32;
pc = 15; continue 'run;
}
15 => {
rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m26, &[Value::I(s0i)]))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractIterator", "state", "Lcom/google/common/collect/AbstractIterator$State;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractIterator$State", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 54, 2i32 => 52, _ => 56 }; continue 'run;
}
52 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
54 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
56 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c292::m4, &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "FAILED", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "state", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractIterator", "computeNext", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractIterator", "state", "Lcom/google/common/collect/AbstractIterator$State;", &s0a)?.r();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "DONE", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 34; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "READY", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "state", &s0a, Value::R(s1a.clone()))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s1a = rt.get_static("com/google/common/collect/AbstractIterator$State", "NOT_READY", "Lcom/google/common/collect/AbstractIterator$State;")?.r();
rt.put_field("com/google/common/collect/AbstractIterator", "state", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractIterator", "next", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c904::m0"), &[Value::R(s0a.clone())]))?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/AbstractIterator", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/AbstractIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/AbstractIterator", "next", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/NullnessCasts").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c904::m0"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/AbstractIterator",
    super_name: "com/google/common/collect/UnmodifiableIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "computeNext", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "endOfData", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryToComputeNext", descriptor: "()Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "peek", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()TT;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "state", descriptor: "Lcom/google/common/collect/AbstractIterator$State;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "next", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("TT;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Lcom/google/common/collect/UnmodifiableIterator<TT;>;"), annotations: &[] },
    record: &[],
};
