#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c972::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/Map", "clear", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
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
let mut l4a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map$Entry"));
if s0i == 0 { pc = 67; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m75, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 61; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 65; continue 'run; }
pc = 61; continue 'run;
}
61 => {
s0i = 1i32;
pc = 66; continue 'run;
}
65 => {
s0i = 0i32;
pc = 66; continue 'run;
}
66 => {
return Ok(Value::I(s0i));
}
67 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map$Entry"));
if s0i == 0 { pc = 41; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "remove", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
41 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = match rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "java/util/Collection") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = match rt.enter(crate::m3_library_guava_33_6_0_jre::c972::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
12 => {
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0i = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m40, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/UnsupportedOperationException") { s0a = Some(thrown.0); pc = 12; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
s1a = match rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.check_cast(s1a.take(), "java/util/Collection") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = match rt.enter(crate::m3_library_guava_33_6_0_jre::c972::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
12 => {
l2a = s0a.take();
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m9, &[Value::I(s0i)]))?.r();
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 31; continue 'run;
}
31 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 88; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l5a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map$Entry"));
if s0i == 0 { pc = 88; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l5a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l6a = s0a.take();
s0a = l3a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 88; continue 'run;
}
88 => {
pc = 31; continue 'run;
}
91 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$EntrySet", "map", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "retainAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/UnsupportedOperationException") { s0a = Some(thrown.0); pc = 12; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Maps$EntrySet",
    super_name: "com/google/common/collect/Sets$ImprovedAbstractSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "retainAll", descriptor: "(Ljava/util/Collection;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Collection<*>;)Z"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/Sets$ImprovedAbstractSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] },
    record: &[],
};
