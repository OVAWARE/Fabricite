#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 12; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s1a = None;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = l1a.clone();
s0a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c6::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s1a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 72; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("Got a value of unexpected type "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l2a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s5a.clone())])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = Some(rt.intern(", when the value should be an instance of "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l3a.clone();
s5a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
72 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "serializers", "()Lorg/spongepowered/configurate/serialize/TypeSerializerCollection;", &[Value::R(s0a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/TypeSerializerCollection", "get", "(Ljava/lang/reflect/Type;)Lorg/spongepowered/configurate/serialize/TypeSerializer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_none() { pc = 110; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l4a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s3a.clone())])?.r();
rt.invoke(Call::Interface, "org/spongepowered/configurate/serialize/TypeSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 166; continue 'run;
}
110 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "acceptsType", "(Ljava/lang/Class;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 137; continue 'run; }
pc = 126; continue 'run;
}
126 => {
s0a = l0a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 166; continue 'run;
}
137 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = Some(rt.intern("No serializer available for type "));
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = l1a.clone();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m6, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
166 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "self", "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "set", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "set", "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ScopedConfigurationNode", "set", "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ScopedConfigurationNode",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/ConfigurationNode"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "self", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendListNode", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x481, signature: Some("([Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "(Ljava/lang/Iterable;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Iterable<*>;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lorg/spongepowered/configurate/ConfigurationNode;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;TV;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;TV;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Ljava/lang/Class;Ljava/util/List;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;Ljava/util/List<TV;>;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/List;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;Ljava/util/List<TV;>;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Object;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "childrenList", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/List<TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "childrenMap", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Map<Ljava/lang/Object;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<TV;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<TV;TN;TN;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "act", descriptor: "(Lorg/spongepowered/configurate/util/CheckedConsumer;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/util/CheckedConsumer<-TN;TE;>;)TN;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;Ljava/lang/Object;)Lorg/spongepowered/configurate/ScopedConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;TV;)TN;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendListNode", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/List;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Ljava/lang/Class;Ljava/util/List;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "(Ljava/lang/Iterable;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<N::Lorg/spongepowered/configurate/ScopedConfigurationNode<TN;>;>Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] },
    record: &[],
};
