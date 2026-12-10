#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "get", "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(Obj::class("java/util/List"));
s2i = 1i32;
s2a = rt.new_ref_array("java/lang/reflect/Type", s2i)?;
s3a = s2a.clone(); 
s4i = 0i32;
s5a = l1a.clone();
rt.array_store(&s3a, s4i, Value::R(s5a.clone()))?;
s1a = rt.init("io/leangen/geantyref/TypeFactory").and_then(|()| rt.enter(::calcite_conformance_m3_io_leangen_geantyref_geantyref::m3_io_leangen_geantyref_geantyref::c14::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "get", "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "STRING", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "rawScalar", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "tryDeserialize", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getInt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "INTEGER", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "rawScalar", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "tryDeserialize", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
l2a = s0a.take();
s0a = l2a.clone();
if s0a.is_none() { pc = 25; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
25 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "options", "()Lorg/spongepowered/configurate/ConfigurationOptions;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "org/spongepowered/configurate/ConfigurationOptions", "shouldCopyDefaults", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 55; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0i = l1i;
if s0i == 0 { pc = 55; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = rt.get_static("org/spongepowered/configurate/serialize/Scalars", "INTEGER", "Lorg/spongepowered/configurate/serialize/ScalarSerializer;")?.r();
s1a = rt.get_static("java/lang/Integer", "TYPE", "Ljava/lang/Class;")?.r();
s2i = l1i;
s2a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)])?.r();
s3a = l0a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/ScalarSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
pc = 55; continue 'run;
}
55 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/ConfigurationNode",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "key", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parent", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x481, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "node", descriptor: "(Ljava/lang/Iterable;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Iterable<*>;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "hasChild", descriptor: "([Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x481, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasChild", descriptor: "(Ljava/lang/Iterable;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/Iterable<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "virtual", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "options", descriptor: "()Lorg/spongepowered/configurate/ConfigurationOptions;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNull", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isList", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isMap", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "empty", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "childrenList", descriptor: "()Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/List<+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "childrenMap", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Map<Ljava/lang/Object;+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;+Lorg/spongepowered/configurate/ConfigurationNode;+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMapCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<Ljava/util/Map$Entry<*TV;>;+Lorg/spongepowered/configurate/ConfigurationNode;+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/stream/Collector<TV;+Lorg/spongepowered/configurate/ConfigurationNode;+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toListCollector", descriptor: "(Ljava/lang/Class;)Ljava/util/stream/Collector;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/stream/Collector<TV;+Lorg/spongepowered/configurate/ConfigurationNode;+Lorg/spongepowered/configurate/ConfigurationNode;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "require", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "require", descriptor: "(Ljava/lang/Class;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "require", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;Ljava/util/function/Supplier<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;)Ljava/lang/Object;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Class;Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;Ljava/util/function/Supplier<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/reflect/Type;Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/reflect/Type;Ljava/util/function/Supplier<*>;)Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Lio/leangen/geantyref/TypeToken;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/List;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;Ljava/util/List<TV;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/function/Supplier;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;Ljava/util/function/Supplier<Ljava/util/List<TV;>;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Ljava/lang/Class;)Ljava/util/List;", is_static: false, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Ljava/lang/Class;Ljava/util/List;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;Ljava/util/List<TV;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getList", descriptor: "(Ljava/lang/Class;Ljava/util/function/Supplier;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;Ljava/util/function/Supplier<Ljava/util/List<TV;>;>;)Ljava/util/List<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getString", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "()F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getFloat", descriptor: "(F)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDouble", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDouble", descriptor: "(D)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "()I", is_static: false, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getInt", descriptor: "(I)I", is_static: false, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLong", descriptor: "()J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLong", descriptor: "(J)J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBoolean", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getBoolean", descriptor: "(Z)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;TV;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;TV;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Ljava/lang/Class;Ljava/util/List;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Class<TV;>;Ljava/util/List<TV;>;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "setList", descriptor: "(Lio/leangen/geantyref/TypeToken;Ljava/util/List;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<V:Ljava/lang/Object;>(Lio/leangen/geantyref/TypeToken<TV;>;Ljava/util/List<TV;>;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "raw", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rawScalar", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeFrom", descriptor: "(Lorg/spongepowered/configurate/ConfigurationNode;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeChild", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendListNode", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationVisitor<TS;TT;TE;>;)TT;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;E:Ljava/lang/Exception;>(Lorg/spongepowered/configurate/ConfigurationVisitor<TS;TT;TE;>;TS;)TT;^TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe<TS;TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "visit", descriptor: "(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<S:Ljava/lang/Object;T:Ljava/lang/Object;>(Lorg/spongepowered/configurate/ConfigurationVisitor$Safe<TS;TT;>;TS;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;TV;)Lorg/spongepowered/configurate/ConfigurationNode;"), annotations: &[] }, default: None },
        MethodInfo { name: "hint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ownHint", descriptor: "(Lorg/spongepowered/configurate/RepresentationHint;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lorg/spongepowered/configurate/RepresentationHint<TV;>;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "ownHints", descriptor: "()Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Map<Lorg/spongepowered/configurate/RepresentationHint<*>;*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$7", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$6", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$5", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toListCollector$4", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$3", descriptor: "(Ljava/lang/Class;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/util/Map$Entry;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$2", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$1", descriptor: "(Lio/leangen/geantyref/TypeToken;Lorg/spongepowered/configurate/ConfigurationNode;Ljava/util/Map$Entry;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toMapCollector$0", descriptor: "()Lorg/spongepowered/configurate/ConfigurationNode;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NUMBER_DEF", descriptor: "I", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
