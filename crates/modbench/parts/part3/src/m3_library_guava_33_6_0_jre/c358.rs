#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c911::m8"), &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/base/Function")?;
rt.put_field("com/google/common/collect/ByFunctionOrdering", "function", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "com/google/common/collect/Ordering")?;
rt.put_field("com/google/common/collect/ByFunctionOrdering", "ordering", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "ordering", "Lcom/google/common/collect/Ordering;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s2a)?.r();
s3a = l2a.clone();
s2a = rt.invoke(Call::Interface, "com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Ordering", "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ByFunctionOrdering"));
if s0i == 0 { pc = 55; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ByFunctionOrdering")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s1a)?.r();
s0i = rt.invoke(Call::Interface, "com/google/common/base/Function", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "ordering", "Lcom/google/common/collect/Ordering;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "ordering", "Lcom/google/common/collect/Ordering;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 53; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0i = 1i32;
pc = 54; continue 'run;
}
53 => {
s0i = 0i32;
pc = 54; continue 'run;
}
54 => {
return Ok(Value::I(s0i));
}
55 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "ordering", "Lcom/google/common/collect/Ordering;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0i = rt.invoke(Call::Static, "java/util/Objects", "hash", "([Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "ordering", "Lcom/google/common/collect/Ordering;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(".onResultOf("));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ByFunctionOrdering", "function", "Lcom/google/common/base/Function;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ByFunctionOrdering",
    super_name: "com/google/common/collect/Ordering",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/base/Function;Lcom/google/common/collect/Ordering;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/base/Function<TF;+TT;>;Lcom/google/common/collect/Ordering<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TF;TF;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "function", descriptor: "Lcom/google/common/base/Function;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/base/Function<TF;+TT;>;"), annotations: &[] } }, FieldInfo { name: "ordering", descriptor: "Lcom/google/common/collect/Ordering;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("Lcom/google/common/collect/Ordering<TT;>;"), annotations: &[] } }, FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: Some("<F:Ljava/lang/Object;T:Ljava/lang/Object;>Lcom/google/common/collect/Ordering<TF;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
