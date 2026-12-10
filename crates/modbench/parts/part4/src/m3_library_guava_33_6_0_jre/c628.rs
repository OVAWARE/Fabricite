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
rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Comparator")?;
rt.put_field("com/google/common/collect/ImmutableSortedMap$Builder", "comparator", &s0a, Value::R(s1a.clone()))?;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c563::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "size", "I", &s0a)?.i();
pc = match s0i { 0i32 => 32, 1i32 => 40, _ => 73 }; continue 'run;
}
32 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m4, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
40 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s0a)?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m96, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
73 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "comparator", "Ljava/util/Comparator;", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "entries", "[Ljava/util/Map$Entry;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableSortedMap$Builder", "size", "I", &s3a)?.i();
s0a = rt.init("com/google/common/collect/ImmutableSortedMap").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c630::m97, &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("ImmutableSortedMap.Builder does not yet implement buildKeepingLast()"));
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "buildKeepingLast", "()Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "buildOrThrow", "()Lcom/google/common/collect/ImmutableSortedMap;", &[Value::R(s0a.clone())])?.r();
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "combine", "(Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "putAll", "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "putAll", "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "put", "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSortedMap$Builder", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSortedMap$Builder",
    super_name: "com/google/common/collect/ImmutableMap$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;TV;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<+TK;+TV;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orderEntriesByValue", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/util/Comparator<-TV;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableSortedMap$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;)Lcom/google/common/collect/ImmutableSortedMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildOrThrow", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildKeepingLast", descriptor: "()Lcom/google/common/collect/ImmutableSortedMap;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/collect/ImmutableSortedMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "buildKeepingLast", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "buildOrThrow", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "orderEntriesByValue", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "put", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableMap$Builder;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "comparator", descriptor: "Ljava/util/Comparator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Comparator<-TK;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMap$Builder<TK;TV;>;"), annotations: &[] },
    record: &[],
};
