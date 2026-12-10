#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/RegularImmutableBiMap", "EMPTY", "Lcom/google/common/collect/RegularImmutableBiMap;")?.r();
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/SingletonImmutableBiMap")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c980::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c570::m21, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "inverse", "()Lcom/google/common/collect/ImmutableBiMap;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "keySet", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("should never be called"));
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("java/lang/UnsupportedOperationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/UnsupportedOperationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableBiMap$SerializedForm")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c541::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/io/InvalidObjectException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Use SerializedForm"));
rt.invoke(Call::Special, "java/io/InvalidObjectException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "createValues", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "values", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "values", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableBiMap", "values", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableBiMap",
    super_name: "com/google/common/collect/ImmutableMap",
    interfaces: &["com/google/common/collect/BiMap"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toImmutableBiMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;TK;TV;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ofEntries", descriptor: "([Ljava/util/Map$Entry;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>([Ljava/util/Map$Entry<+TK;+TV;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "builder", descriptor: "()Lcom/google/common/collect/ImmutableBiMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Lcom/google/common/collect/ImmutableBiMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "builderWithExpectedSize", descriptor: "(I)Lcom/google/common/collect/ImmutableBiMap$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Lcom/google/common/collect/ImmutableBiMap$Builder<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/util/Map;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<+TK;+TV;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyOf", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableBiMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/lang/Iterable<+Ljava/util/Map$Entry<+TK;+TV;>;>;)Lcom/google/common/collect/ImmutableBiMap<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/ImmutableBiMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/ImmutableBiMap<TV;TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()Lcom/google/common/collect/ImmutableSet<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forcePut", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(TK;TV;)TV;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readObject", descriptor: "(Ljava/io/ObjectInputStream;)V", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toImmutableMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableMap<TK;TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "toImmutableMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/function/BinaryOperator;)Ljava/util/stream/Collector;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<-TT;+TK;>;Ljava/util/function/Function<-TT;+TV;>;Ljava/util/function/BinaryOperator<TV;>;)Ljava/util/stream/Collector<TT;*Lcom/google/common/collect/ImmutableMap<TK;TV;>;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "createValues", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1040, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "inverse", descriptor: "()Lcom/google/common/collect/BiMap;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Set;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-889275714)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableMap<TK;TV;>;Lcom/google/common/collect/BiMap<TK;TV;>;"), annotations: &[] },
    record: &[],
};
