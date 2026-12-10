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
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isList", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 107; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l2a.clone();
s1a = Some(Obj::class("java/lang/String"));
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "getList", "(Ljava/lang/Class;)Ljava/util/List;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 41; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = Some(rt.intern("."));
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/String", s1i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
41 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1i = 1i32;
if s0i != s1i { pc = 69; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/String", s1i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
69 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
s1a = l3a.clone();
s2i = 1i32;
s3a = l3a.clone();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s1a = rt.invoke(Call::Interface, "java/util/List", "subList", "(II)Ljava/util/List;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s2a = rt.get_static("org/spongepowered/configurate/serialize/PathSerializer", "EMPTY_STRING_ARRAY", "[Ljava/lang/String;")?.r();
s1a = rt.invoke(Call::Interface, "java/util/List", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/String;")?;
s0a = rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
107 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isMap", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 126; continue 'run; }
pc = 116; continue 'run;
}
116 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Paths must be a list of strings, or a single string"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
126 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "rawScalar", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 147; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("must have scalar value"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
147 => {
s0a = l3a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/net/URI"));
if s0i == 0 { pc = 162; continue 'run; }
pc = 154; continue 'run;
}
154 => {
s0a = l3a.clone();
s0a = rt.check_cast(s0a.take(), "java/net/URI")?;
s0a = rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/net/URI;)Ljava/nio/file/Path;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
162 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s1a = rt.new_ref_array("java/lang/String", s1i)?;
s0a = rt.invoke(Call::Static, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l3a.clone();
s1a = None;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::Void);
}
13 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "isList", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 85; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l3a.clone();
s1a = None;
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/nio/file/Path", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 38; continue 'run;
}
38 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 82; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/nio/file/Path")?;
l5a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "appendListNode", "()Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone())])?.r();
s1a = l5a.clone();
s1a = rt.invoke(Call::Interface, "java/nio/file/Path", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 38; continue 'run;
}
82 => {
pc = 131; continue 'run;
}
85 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/nio/file/Path", "getFileSystem", "()Ljava/nio/file/FileSystem;", &[Value::R(s0a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/nio/file/FileSystems", "getDefault", "()Ljava/nio/file/FileSystem;", &[])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 118; continue 'run; }
pc = 100; continue 'run;
}
100 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/net/URI"));
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/nio/file/Path", "toUri", "()Ljava/net/URI;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "set", "(Ljava/lang/Class;Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 131; continue 'run;
}
118 => {
s0a = l3a.clone();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/nio/file/Path", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "org/spongepowered/configurate/ConfigurationNode", "raw", "(Ljava/lang/Object;)Lorg/spongepowered/configurate/ConfigurationNode;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 131; continue 'run;
}
131 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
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
s2a = l2a.clone();
s2a = rt.check_cast(s2a.take(), "java/nio/file/Path")?;
s3a = l3a.clone();
rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/PathSerializer", "serialize", "(Ljava/lang/reflect/Type;Ljava/nio/file/Path;Lorg/spongepowered/configurate/ConfigurationNode;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/serialize/PathSerializer", "deserialize", "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/nio/file/Path;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_ref_array("java/lang/String", s0i)?;
rt.put_static("org/spongepowered/configurate/serialize/PathSerializer", "EMPTY_STRING_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/serialize/PathSerializer")?;
s1a = s0a.clone(); 
rt.enter(crate::m1_org_spongepowered_configurate_core::c146::m0, &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/serialize/PathSerializer", "INSTANCE", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/nio/file/Path"));
rt.put_static("org/spongepowered/configurate/serialize/PathSerializer", "TYPE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/PathSerializer",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/serialize/TypeSerializer"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/nio/file/Path;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/nio/file/Path;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "serialize", descriptor: "(Ljava/lang/reflect/Type;Ljava/lang/Object;Lorg/spongepowered/configurate/ConfigurationNode;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "deserialize", descriptor: "(Ljava/lang/reflect/Type;Lorg/spongepowered/configurate/ConfigurationNode;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_STRING_ARRAY", descriptor: "[Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "INSTANCE", descriptor: "Lorg/spongepowered/configurate/serialize/PathSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "TYPE", descriptor: "Ljava/lang/Class;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Ljava/lang/Class<Ljava/nio/file/Path;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/serialize/TypeSerializer<Ljava/nio/file/Path;>;"), annotations: &[] },
    record: &[],
};
