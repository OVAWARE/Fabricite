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
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Comparable")?;
rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("com/google/common/collect/Range").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c918::m41"), &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i >= 0 { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 1i32;
pc = 16; continue 'run;
}
15 => {
s0i = 0i32;
pc = 16; continue 'run;
}
16 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/BoundType", "OPEN", "Lcom/google/common/collect/BoundType;")?.r();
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
s0a = rt.get_static("com/google/common/collect/BoundType", "CLOSED", "Lcom/google/common/collect/BoundType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/Cut$1", "$SwitchMap$com$google$common$collect$BoundType", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/BoundType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 38, 2i32 => 36, _ => 62 }; continue 'run;
}
36 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "next", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 57; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m15, &[]))?.r();
pc = 61; continue 'run;
}
57 => {
s0a = l3a.clone();
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m17, &[Value::R(s0a.clone())]))?.r();
pc = 61; continue 'run;
}
61 => {
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/Cut$1", "$SwitchMap$com$google$common$collect$BoundType", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/BoundType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 60, 2i32 => 36, _ => 62 }; continue 'run;
}
36 => {
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "next", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 55; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m16, &[]))?.r();
pc = 59; continue 'run;
}
55 => {
s0a = l3a.clone();
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m17, &[Value::R(s0a.clone())]))?.r();
pc = 59; continue 'run;
}
59 => {
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = 40i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 93i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::Void);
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "next", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Cut$AboveValue", "leastValueAbove", "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 17; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l2a.clone();
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m17, &[Value::R(s0a.clone())]))?.r();
pc = 20; continue 'run;
}
17 => {
s0a = rt.init("com/google/common/collect/Cut").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m16, &[]))?.r();
pc = 20; continue 'run;
}
20 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s0a)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/Comparable", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
s1i = -1i32;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("/"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/Cut$AboveValue", "endpoint", "Ljava/lang/Comparable;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("\\"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Cut")?;
s0i = rt.enter(crate::m3_library_guava_33_6_0_jre::c422::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Cut$AboveValue",
    super_name: "com/google/common/collect/Cut",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Comparable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "isLessThan", descriptor: "(Ljava/lang/Comparable;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "typeAsLowerBound", descriptor: "()Lcom/google/common/collect/BoundType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "typeAsUpperBound", descriptor: "()Lcom/google/common/collect/BoundType;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withLowerBoundType", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withUpperBoundType", descriptor: "(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/BoundType;Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "describeAsLowerBound", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "describeAsUpperBound", descriptor: "(Ljava/lang/StringBuilder;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "leastValueAbove", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "greatestValueBelow", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Ljava/lang/Comparable;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "canonical", descriptor: "(Lcom/google/common/collect/DiscreteDomain;)Lcom/google/common/collect/Cut;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/DiscreteDomain<TC;>;)Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compareTo", descriptor: "(Ljava/lang/Object;)I", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<C::Ljava/lang/Comparable;>Lcom/google/common/collect/Cut<TC;>;"), annotations: &[] },
    record: &[],
};
