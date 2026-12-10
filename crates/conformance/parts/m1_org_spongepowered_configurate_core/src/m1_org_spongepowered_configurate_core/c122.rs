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
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut l8a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "elementType", "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 38; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
s3a = l3a.clone();
s4a = Some(rt.intern("No applicable type serializer for type"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
38 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isList", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 156; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "childrenList", "()Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "createNew", "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 72; continue 'run;
}
72 => {
s0i = l7i;
s1a = l5a.clone();
s1i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 153; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l0a.clone();
s1i = l7i;
s2a = l6a.clone();
s3a = l4a.clone();
s4a = l3a.clone();
s5a = l5a.clone();
s6i = l7i;
s5a = match rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s5a.clone()), Value::I(s6i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s5a = match rt.check_cast(s5a.take(), "org/spongepowered/configurate/ConfigurationNode") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "deserializeSingle", "(ILjava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 147; continue 'run;
}
115 => {
l8a = s0a.take();
s0a = l8a.clone();
s1a = l5a.clone();
s2i = l7i;
s1a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s1a = rt.check_cast(s1a.take(), "org/spongepowered/configurate/ConfigurationNode")?;
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "org/spongepowered/configurate/ConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l8a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
147 => {
l7i = l7i.wrapping_add(1i32);
pc = 72; continue 'run;
}
153 => {
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
156 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_none() { pc = 196; continue 'run; }
pc = 169; continue 'run;
}
169 => {
s0a = l0a.clone();
s1i = 1i32;
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "createNew", "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l6a.clone();
s3a = l4a.clone();
s4a = l3a.clone();
s5a = l2a.clone();
s3a = rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "deserializeSingle", "(ILjava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = l6a.clone();
return Ok(Value::R(s0a.clone()));
}
196 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "createNew", "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 115; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "elementType", "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l5a = s0a.take();
s0a = l5a.clone();
if s0a.is_some() { pc = 41; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = l4a.clone();
s4a = Some(rt.intern("No applicable type serializer for type"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
41 => {
s0a = l3a.clone();
s1a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
if s0a.is_none() { pc = 70; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = l5a.clone();
s4a = l4a.clone();
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedConsumer", "accept", "(Ljava/lang/Object;)V", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c122::m8, descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/serialize/TypeSerializer;Ljava/lang/reflect/Type;Ljava/lang/Object;)V", is_static: true }, vec![Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "forEachElement", "(Ljava/lang/Object;Lorg/spongepowered/configurate/util/CheckedConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 70; continue 'run;
}
70 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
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
s1i = 0i32;
s2a = l0a.clone();
s3a = l1a.clone();
s2a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "elementType", "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/AbstractListChildSerializer", "createNew", "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
11 => {
l3a = s0a.take();
s0a = None;
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "appendListNode", "()Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l3a.clone();
s3a = l4a.clone();
match rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 43; continue 'run;
}
21 => {
l5a = s0a.take();
s0a = l5a.clone();
s1a = l4a.clone();
s2a = s1a.clone(); 
s2a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "org/spongepowered/configurate/ConfigurationNode", name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/SerializationException", "initPath", "(Ljava/util/function/Supplier;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l5a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
43 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "org/spongepowered/configurate/serialize/SerializationException") { s0a = Some(thrown.0); pc = 21; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/AbstractListChildSerializer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/serialize/TypeSerializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/reflect/Type;TT;Lorg/spongepowered/configurate/ConfigurationNode;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyValue", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationOptions;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "elementType", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/reflect/Type;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNew", descriptor: "(ILjava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(ILjava/lang/reflect/Type;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachElement", descriptor: "(Ljava/lang/Object;Lorg/spongepowered/configurate/util/CheckedConsumer;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(TT;Lorg/spongepowered/configurate/util/CheckedConsumer<Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/SerializationException;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "deserializeSingle", descriptor: "(ILjava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(ITT;Ljava/lang/Object;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$serialize$0", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;Lorg/spongepowered/configurate/serialize/TypeSerializer;Ljava/lang/reflect/Type;Ljava/lang/Object;)V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/TypeSerializer<TT;>;"), annotations: &[] },
    record: &[],
};
