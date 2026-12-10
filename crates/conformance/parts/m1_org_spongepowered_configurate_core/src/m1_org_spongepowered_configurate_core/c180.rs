#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("🌸"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s2a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s2a = Some(rt.intern("_"));
s3a = Some(rt.intern(""));
s1a = rt.invoke(Call::Virtual, "java/lang/String", "replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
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
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/util/EnumLookup", "ENUM_FIELD_CACHE", "Ljava/util/Map;")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c180::m3, descriptor: "(Ljava/lang/Class;)Ljava/util/Map;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/Map", "computeIfAbsent", "(Ljava/lang/Object;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
l2a = s0a.take();
s0a = l2a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("key"));
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Enum")?;
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_none() { pc = 46; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
46 => {
s0a = l2a.clone();
s1a = l1a.clone();
s1a = rt.init("org/spongepowered/configurate/util/EnumLookup").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c180::m1, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Enum")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getEnumConstants", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Enum;")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
s0i = 0i32;
l4i = s0i;
pc = 22; continue 'run;
}
22 => {
s0i = l4i;
s1i = l3i;
if s0i >= s1i { pc = 71; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l2a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Enum", "name", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l1a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Enum", "name", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s1a = rt.init("org/spongepowered/configurate/util/EnumLookup").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c180::m1, &[Value::R(s1a.clone())]))?.r();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "putIfAbsent", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l4i = l4i.wrapping_add(1i32);
pc = 22; continue 'run;
}
71 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableMap", "(Ljava/util/Map;)Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/WeakHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/WeakHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
rt.put_static("org/spongepowered/configurate/util/EnumLookup", "ENUM_FIELD_CACHE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/EnumLookup",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "processKey", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lookupEnum", descriptor: "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Enum<TT;>;>(Ljava/lang/Class<TT;>;Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$lookupEnum$0", descriptor: "(Ljava/lang/Class;)Ljava/util/Map;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ENUM_FIELD_CACHE", descriptor: "Ljava/util/Map;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Ljava/util/Map<Ljava/lang/Class<+Ljava/lang/Enum<*>;>;Ljava/util/Map<Ljava/lang/String;Ljava/lang/Enum<*>;>;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
