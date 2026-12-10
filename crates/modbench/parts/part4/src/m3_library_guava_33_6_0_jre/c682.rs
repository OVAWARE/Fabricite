#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c825::m8, &[Value::I(s0i)]))?.r();
l3a = s0a.take();
s0a = None;
l4a = s0a.take();
s0i = 0i32;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l6i;
s1i = l0i;
if s0i >= s1i { pc = 157; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s1i = l6i;
s2a = l1a.clone();
s3i = l6i;
s2a = rt.array_load(&s2a, s3i)?.r();
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "java/util/Map$Entry")?;
s2a = rt.init("com/google/common/collect/RegularImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c939::m5, &[Value::R(s2a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l1a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l1a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = l3a.clone();
s1a = l7a.clone();
s2a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l9a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 151; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0i = l2i;
if s0i == 0 { pc = 122; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = Some(rt.intern("key"));
s1a = l1a.clone();
s2i = l6i;
s1a = rt.array_load(&s1a, s2i)?.r();
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = l1a.clone();
s4i = l6i;
s3a = rt.array_load(&s3a, s4i)?.r();
s3a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("="));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l9a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m18, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
122 => {
s0a = l4a.clone();
if s0a.is_some() { pc = 136; continue 'run; }
pc = 127; continue 'run;
}
127 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l4a = s0a.take();
pc = 136; continue 'run;
}
136 => {
s0a = l4a.clone();
s1a = l7a.clone();
s2a = l8a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l5i = l5i.wrapping_add(1i32);
pc = 151; continue 'run;
}
151 => {
l6i = l6i.wrapping_add(1i32);
pc = 14; continue 'run;
}
157 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 278; continue 'run; }
pc = 162; continue 'run;
}
162 => {
s0i = l0i;
s1i = l5i;
s0i = s0i.wrapping_sub(s1i);
s0a = rt.new_ref_array("java/util/Map$Entry", s0i)?;
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
s0i = 0i32;
l8i = s0i;
pc = 177; continue 'run;
}
177 => {
s0i = l7i;
s1i = l0i;
if s0i >= s1i { pc = 275; continue 'run; }
pc = 183; continue 'run;
}
183 => {
s0a = l1a.clone();
s1i = l7i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l9a = s0a.take();
s0a = l9a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l10a = s0a.take();
s0a = l4a.clone();
s1a = l10a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "containsKey", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 259; continue 'run; }
pc = 216; continue 'run;
}
216 => {
s0a = l4a.clone();
s1a = l10a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l11a = s0a.take();
s0a = l11a.clone();
if s0a.is_some() { pc = 235; continue 'run; }
pc = 232; continue 'run;
}
232 => {
pc = 269; continue 'run;
}
235 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapEntry")?;
s1a = s0a.clone(); 
s2a = l10a.clone();
s3a = l11a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c573::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
l9a = s0a.take();
s0a = l4a.clone();
s1a = l10a.clone();
s2a = None;
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 259; continue 'run;
}
259 => {
s0a = l6a.clone();
s1i = l8i;
l8i = l8i.wrapping_add(1i32);
s2a = l9a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 269; continue 'run;
}
269 => {
l7i = l7i.wrapping_add(1i32);
pc = 177; continue 'run;
}
275 => {
s0a = l6a.clone();
l1a = s0a.take();
pc = 278; continue 'run;
}
278 => {
s0a = rt.new_object("com/google/common/collect/JdkBackedImmutableMap")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l1a.clone();
s4i = l0i;
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s3a.clone()), Value::I(s4i)]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c682::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m21, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableMap", "delegateMap", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/common/collect/JdkBackedImmutableMap", "entries", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "size", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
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
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMap", "delegateMap", "Ljava/util/Map;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s3a = rt.get_field("com/google/common/collect/JdkBackedImmutableMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s3a)?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c575::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/JdkBackedImmutableMap", "entries", "Lcom/google/common/collect/ImmutableList;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m3_library_guava_33_6_0_jre::c682::m10, descriptor: "(Ljava/util/function/BiConsumer;Ljava/util/Map$Entry;)V", is_static: true }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList", "forEach", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableMapKeySet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c578::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.new_object("com/google/common/collect/ImmutableMapValues")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c582::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m54, &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Interface, "java/util/function/BiConsumer", "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/JdkBackedImmutableMap",
    super_name: "com/google/common/collect/ImmutableMap",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "create", descriptor: "(I[Ljava/util/Map$Entry;Z)Lcom/google/common/collect/ImmutableMap;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I[Ljava/util/Map$Entry<TK;TV;>;Z)Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Map;Lcom/google/common/collect/ImmutableList;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Map<TK;TV;>;Lcom/google/common/collect/ImmutableList<Ljava/util/Map$Entry<TK;TV;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "createEntrySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/BiConsumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/BiConsumer<-TK;-TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "createKeySet", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "isPartialView", descriptor: "()Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$forEach$0", descriptor: "(Ljava/util/function/BiConsumer;Ljava/util/Map$Entry;)V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "delegateMap", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Ljava/util/Map<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "entries", descriptor: "Lcom/google/common/collect/ImmutableList;", is_static: false, constant: None, meta: Meta { access: 0x92, signature: Some("Lcom/google/common/collect/ImmutableList<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
