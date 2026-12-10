#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$target", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$maker", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 154; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = i32::from(rt.instance_of(&s0a, "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$ImplicitProvider"));
if s0i == 0 { pc = 106; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$ImplicitProvider") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$ImplicitProvider", "provider", "Ljava/util/function/Supplier;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 103; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/reflect/Field") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
if s0a.is_some() { pc = 103; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/reflect/Field") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l1a.clone();
s2a = l5a.clone();
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 103; continue 'run;
}
103 => {
pc = 127; continue 'run;
}
106 => {
s0a = l4a.clone();
s0a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/reflect/Field") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = l1a.clone();
s2a = l4a.clone();
s2a = match rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "set", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 127; continue 'run;
}
127 => {
pc = 151; continue 'run;
}
130 => {
l5a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$target", "Ljava/lang/reflect/AnnotatedType;", &s2a)?.r();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
151 => {
pc = 12; continue 'run;
}
154 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 130; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$maker", "Ljava/util/function/Supplier;", &s0a)?.r();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = None;
pc = 20; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$maker", "Ljava/util/function/Supplier;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Supplier", "get", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
pc = 20; continue 'run;
}
20 => {
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 49; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "val$target", "Ljava/lang/reflect/AnnotatedType;", &s2a)?.r();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.get_field("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "this$0", "Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;", &s3a)?.r();
s3a = rt.init("org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c59::m6, &[Value::R(s3a.clone())]))?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m3, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
49 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "complete", "(Ljava/lang/Object;Ljava/util/Map;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = l2a.clone();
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
s1a = rt.check_cast(s1a.take(), "java/util/Map")?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "complete", "(Ljava/util/Map;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1", "begin", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer$1",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;Ljava/lang/reflect/AnnotatedType;Ljava/util/function/Supplier;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "begin", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Ljava/lang/Object;Ljava/util/Map;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Object;Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Ljava/util/Map;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "canCreateInstances", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "begin", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$target", descriptor: "Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$maker", descriptor: "Ljava/util/function/Supplier;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lorg/spongepowered/configurate/objectmapping/ObjectFieldDiscoverer;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$MutableInstanceFactory<Ljava/util/Map<Ljava/lang/reflect/Field;Ljava/lang/Object;>;>;"), annotations: &[] },
    record: &[],
};
