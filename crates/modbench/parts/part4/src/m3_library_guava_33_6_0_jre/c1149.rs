#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/escape/ArrayBasedEscaperMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.init("com/google/common/escape/ArrayBasedEscaperMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1149::m3, &[Value::R(s2a.clone())]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c1149::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.put_field("com/google/common/escape/ArrayBasedEscaperMap", "replacementArray", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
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
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/escape/ArrayBasedEscaperMap", "replacementArray", "[[C", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = rt.get_static("com/google/common/escape/ArrayBasedEscaperMap", "EMPTY_REPLACEMENT_ARRAY", "[[C")?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "max", "(Ljava/util/Collection;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Character")?;
s0i = rt.invoke(Call::Virtual, "java/lang/Character", "charValue", "()C", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s0a = rt.new_ref_array("[C", s0i)?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 53; continue 'run;
}
53 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 97; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Character")?;
l4a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Character", "charValue", "()C", &[Value::R(s1a.clone())])?.i();
s2a = l0a.clone();
s3a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/lang/String")?;
s2a = rt.invoke(Call::Virtual, "java/lang/String", "toCharArray", "()[C", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 53; continue 'run;
}
97 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s1i = 0i32;
s0a = rt.new_multi_array("[[C", &[s0i, s1i])?;
rt.put_static("com/google/common/escape/ArrayBasedEscaperMap", "EMPTY_REPLACEMENT_ARRAY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/escape/ArrayBasedEscaperMap",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(Ljava/util/Map;)Lcom/google/common/escape/ArrayBasedEscaperMap;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Map<Ljava/lang/Character;Ljava/lang/String;>;)Lcom/google/common/escape/ArrayBasedEscaperMap;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "([[C)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getReplacementArray", descriptor: "()[[C", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createReplacementArray", descriptor: "(Ljava/util/Map;)[[C", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Map<Ljava/lang/Character;Ljava/lang/String;>;)[[C"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "replacementArray", descriptor: "[[C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_REPLACEMENT_ARRAY", descriptor: "[[C", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
