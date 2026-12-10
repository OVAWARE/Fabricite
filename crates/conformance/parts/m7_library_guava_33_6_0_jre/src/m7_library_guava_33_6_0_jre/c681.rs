#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c825::m8, &[Value::I(s0i)]))?.r();
l2a = s0a.take();
s0i = l0i;
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c825::m8, &[Value::I(s0i)]))?.r();
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 13; continue 'run;
}
13 => {
s0i = l4i;
s1i = l0i;
if s0i >= s1i { pc = 180; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l1a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
s0a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c939::m5, &[Value::R(s0a.clone())]))?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1i = l4i;
s2a = l5a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l2a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l6a.clone();
if s0a.is_none() { pc = 107; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = Some(rt.intern("key"));
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("="));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l6a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c570::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
107 => {
s0a = l3a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 174; continue 'run; }
pc = 134; continue 'run;
}
134 => {
s0a = Some(rt.intern("value"));
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l7a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("="));
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s3i = l4i;
s2a = rt.array_load(&s2a, s3i)?.r();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c570::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
174 => {
l4i = l4i.wrapping_add(1i32);
pc = 13; continue 'run;
}
180 => {
s0a = l1a.clone();
s1i = l0i;
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c559::m22, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l4a = s0a.take();
s0a = rt.new_object("com/google/common/collect/JdkBackedImmutableBiMap")?;
s1a = s0a.clone(); 
s2a = l4a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = None;
rt.enter(crate::m7_library_guava_33_6_0_jre::c681::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m7_library_guava_33_6_0_jre::c542::m17, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableBiMap", "entries", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableBiMap", "forwardDelegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableBiMap", "backwardDelegate", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableBiMap", "inverse", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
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
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "inverse", "Lcom/google/common/collect/JdkBackedImmutableBiMap;", &s0a)?.r();
if s0a.is_none() { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "inverse", "Lcom/google/common/collect/JdkBackedImmutableBiMap;", &s0a)?.r();
pc = 18; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.enter(crate::m7_library_guava_33_6_0_jre::c681::m4, &[Value::R(s0a.clone())])?.r();
pc = 18; continue 'run;
}
18 => {
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "lazyInverse", "Lcom/google/common/collect/JdkBackedImmutableBiMap;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 44; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/JdkBackedImmutableBiMap")?;
s2a = s1a.clone(); 
s3a = rt.new_object("com/google/common/collect/JdkBackedImmutableBiMap$InverseEntries")?;
s4a = s3a.clone(); 
s5a = l0a.clone();
s5a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s5a)?.r();
rt.enter(crate::m7_library_guava_33_6_0_jre::c680::m0, &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s4a = l0a.clone();
s4a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "backwardDelegate", "Ljava/util/Map;", &s4a)?.r();
s5a = l0a.clone();
s5a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "forwardDelegate", "Ljava/util/Map;", &s5a)?.r();
s6a = l0a.clone();
rt.enter(crate::m7_library_guava_33_6_0_jre::c681::m1, &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
rt.put_field("com/google/common/collect/JdkBackedImmutableBiMap", "lazyInverse", &s1a, Value::R(s2a.clone()))?;
pc = 45; continue 'run;
}
44 => {
s0a = l1a.clone();
pc = 45; continue 'run;
}
45 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "forwardDelegate", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntrySet$RegularEntrySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/JdkBackedImmutableBiMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
rt.enter(crate::m7_library_guava_33_6_0_jre::c575::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapKeySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_guava_33_6_0_jre::c578::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
return Ok(Value::I(s0i));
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
s0a = rt.enter(crate::m7_library_guava_33_6_0_jre::c542::m22, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/JdkBackedImmutableBiMap", "inverse", "()Lcom/google/common/collect/ImmutableBiMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/JdkBackedImmutableBiMap",
    super_name: "com/google/common/collect/ImmutableBiMap",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(I[Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I[Ljava/util/Map$Entry<TK;TV;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableList;Ljava/util/Map;Ljava/util/Map;Lcom/google/common/collect/JdkBackedImmutableBiMap;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Lcom/google/common/collect/ImmutableList<Ljava/util/Map$Entry<TK;TV;>;>;Ljava/util/Map<TK;TV;>;Ljava/util/Map<TV;TK;>;Lcom/google/common/collect/JdkBackedImmutableBiMap<TV;TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/ImmutableBiMap;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableBiMap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lazyInverse", descriptor: "()Lcom/google/common/collect/ImmutableBiMap;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()Lcom/google/common/collect/ImmutableBiMap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "createEntrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/BiMap;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "entries", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableList<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] } }, FieldInfo { name: "forwardDelegate", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "backwardDelegate", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Map<TV;TK;>;"), annotations: &[] } }, FieldInfo { name: "inverse", descriptor: "Lcom/google/common/collect/JdkBackedImmutableBiMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/collect/JdkBackedImmutableBiMap<TV;TK;>;"), annotations: &[] } }, FieldInfo { name: "lazyInverse", descriptor: "Lcom/google/common/collect/JdkBackedImmutableBiMap;", is_static: false, constant: None, meta: Meta { access: 0x82, signature: Some("Lcom/google/common/collect/JdkBackedImmutableBiMap<TV;TK;>;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/concurrent/LazyInit;", values: &[] }] } }],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
