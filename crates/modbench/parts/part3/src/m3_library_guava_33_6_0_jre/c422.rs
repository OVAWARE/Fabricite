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
rt.put_field("com/google/common/collect/Cut", "endpoint", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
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
s1a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m15, &[]))?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l1a.clone();
s1a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m16, &[]))?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = -1i32;
return Ok(Value::I(s0i));
}
18 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Cut", "endpoint", "Ljava/lang/Comparable;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/Cut", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0i = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c918::m41"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
if s0i == 0 { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
36 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Cut$AboveValue"));
s1a = l1a.clone();
s1i = i32::from(rt.instance_of(&s1a, "com/google/common/collect/Cut$AboveValue"));
s0i = rt.invoke(Call::Static, "java/lang/Boolean", "compare", "(ZZ)I", &[Value::I(s0i), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Cut", "endpoint", "Ljava/lang/Comparable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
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
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/Cut"));
if s0i == 0 { pc = 31; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/Cut")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s0i = match rt.invoke(Call::Virtual, "com/google/common/collect/Cut", "compareTo", "(Lcom/google/common/collect/Cut;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l3i = s0i;
s0i = l3i;
if s0i != 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0i = 1i32;
pc = 27; continue 'run;
}
26 => {
s0i = 0i32;
pc = 27; continue 'run;
}
27 => {
return Ok(Value::I(s0i));
}
28 => {
l3a = s0a.take();
s0i = 0i32;
return Ok(Value::I(s0i));
}
31 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassCastException") { s0a = Some(thrown.0); pc = 28; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/Cut$BelowAll").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c420::m17, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/collect/Cut$AboveAll").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c418::m16, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/Cut$BelowValue")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c421::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/Cut$AboveValue")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c419::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Cut",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Comparable", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Comparable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isLessThan", descriptor: "(Ljava/lang/Comparable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(TC;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "typeAsLowerBound", descriptor: "()Lcom/google/common/collect/BoundType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "typeAsUpperBound", descriptor: "()Lcom/google/common/collect/BoundType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLowerBoundType", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withUpperBoundType", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "describeAsLowerBound", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "describeAsUpperBound", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leastValueAbove", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatestValueBelow", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "canonical", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Lcom/google/common/collect/Cut;)I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/common/collect/Cut<TC;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "endpoint", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "belowAll", descriptor: "()Lcom/google/common/collect/Cut;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<C::Ljava/lang/Comparable;>()Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "aboveAll", descriptor: "()Lcom/google/common/collect/Cut;", is_static: true, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<C::Ljava/lang/Comparable;>()Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "belowValue", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/Cut;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<C::Ljava/lang/Comparable;>(TC;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "aboveValue", descriptor: "(Ljava/lang/Comparable;)Lcom/google/common/collect/Cut;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<C::Ljava/lang/Comparable;>(TC;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "endpoint", descriptor: "Ljava/lang/Comparable;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("TC;"), annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x420, signature: Some("<C::Ljava/lang/Comparable;>Ljava/lang/Object;Ljava/lang/Comparable<Lcom/google/common/collect/Cut<TC;>;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
