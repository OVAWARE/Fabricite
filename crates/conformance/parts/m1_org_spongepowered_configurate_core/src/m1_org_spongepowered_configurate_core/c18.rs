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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/ConfigurationOptions$Lazy", "DEFAULTS", "Lorg/spongepowered/configurate/ConfigurationOptions;")?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("org/spongepowered/configurate/AutoValue_ConfigurationOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s4a.clone())])?.r();
s5a = l0a.clone();
s5a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s5a.clone())])?.r();
s6a = l0a.clone();
s6i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s6a.clone())])?.i();
s7a = l0a.clone();
s7i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s7a.clone())])?.i();
rt.enter(crate::m1_org_spongepowered_configurate_core::c4::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("org/spongepowered/configurate/AutoValue_ConfigurationOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s4a.clone())])?.r();
s5a = l1a.clone();
if s5a.is_some() { pc = 37; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s5a = None;
pc = 41; continue 'run;
}
37 => {
s5a = l1a.clone();
s5a = rt.init("org/spongepowered/configurate/util/UnmodifiableCollections").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c199::m2, &[Value::R(s5a.clone())]))?.r();
pc = 41; continue 'run;
}
41 => {
s6a = l0a.clone();
s6i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s6a.clone())])?.i();
s7a = l0a.clone();
s7i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s7a.clone())])?.i();
rt.enter(crate::m1_org_spongepowered_configurate_core::c4::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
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
s1a = Some(rt.intern("type"));
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
18 => {
s0a = l2a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 30; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
30 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m5, &[Value::R(s1a.clone())]))?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
52 => {
s0a = l1a.clone();
s0a = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m3, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 74; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 74; continue 'run; }
pc = 72; continue 'run;
}
72 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
74 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 82; continue 'run;
}
82 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 118; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Class")?;
l5a = s0a.take();
s0a = l5a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isAssignableFrom", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 115; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
115 => {
pc = 82; continue 'run;
}
118 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s0a.clone())])?.i();
s1i = l1i;
if s0i != s1i { pc = 10; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
10 => {
s0a = rt.new_object("org/spongepowered/configurate/AutoValue_ConfigurationOptions")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "mapFactory", "()Lorg/spongepowered/configurate/util/MapFactory;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "header", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l0a.clone();
s4a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s4a.clone())])?.r();
s5a = l0a.clone();
s5a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "nativeTypes", "()Ljava/util/Set;", &[Value::R(s5a.clone())])?.r();
s6i = l1i;
s7a = l0a.clone();
s7i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "implicitInitialization", "()Z", &[Value::R(s7a.clone())])?.i();
rt.enter(crate::m1_org_spongepowered_configurate_core::c4::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::I(s6i), Value::I(s7i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ConfigurationOptions",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaults", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapFactory", descriptor: "()Lorg/spongepowered/configurate/util/MapFactory;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapFactory", descriptor: "(Lorg/spongepowered/configurate/util/MapFactory;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "header", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "header", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializers", descriptor: "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializers", descriptor: "(Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serializers", descriptor: "(Ljava/util/function/Consumer;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/util/function/Consumer<Lorg/spongepowered/configurate/serialize/TypeSerializerCollection$Builder;>;)Lorg/spongepowered/configurate/ConfigurationOptions;"), annotations: &[] }, default: None },
        MethodInfo { name: "nativeTypes", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: Some("()Ljava/util/Set<Ljava/lang/Class<*>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "nativeTypes", descriptor: "(Ljava/util/Set;)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Set<Ljava/lang/Class<*>;>;)Lorg/spongepowered/configurate/ConfigurationOptions;"), annotations: &[] }, default: None },
        MethodInfo { name: "acceptsType", descriptor: "(Ljava/lang/Class;)Z", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "shouldCopyDefaults", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shouldCopyDefaults", descriptor: "(Z)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "implicitInitialization", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "implicitInitialization", descriptor: "(Z)Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/errorprone/annotations/CheckReturnValue;", "Lcom/google/auto/value/AutoValue;"],
    meta: Meta { access: 0x421, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/CheckReturnValue;", values: &[] }] },
    record: &[],
};
