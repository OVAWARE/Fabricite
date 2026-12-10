#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 12; continue 'run;
}
12 => {
s0i = l4i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 138; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l3a.clone();
s1i = l4i;
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "codePointAt", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0i = l5i;
s1i = l2i;
if s0i != s1i { pc = 61; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0i = l4i;
if s0i == 0 { pc = 132; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = l4i;
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
if s0i == s1i { pc = 132; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l3a.clone();
s1i = l4i;
s2i = l1i;
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setCharAt", "(IC)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
pc = 132; continue 'run;
}
61 => {
s0i = l5i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isUpperCase", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 132; continue 'run; }
pc = 69; continue 'run;
}
69 => {
s0a = l3a.clone();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s2i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "insert", "(IC)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
s0i = l5i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "toLowerCase", "(I)I", &[Value::I(s0i)])?.i();
l6i = s0i;
s0i = l6i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isBmpCodePoint", "(I)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 107; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = l3a.clone();
s1i = l4i;
s2i = l6i;
s2i = (s2i as u16) as i32;
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setCharAt", "(IC)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
pc = 132; continue 'run;
}
107 => {
s0a = l3a.clone();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s2i = l6i;
s2i = rt.invoke(Call::Static, "java/lang/Character", "highSurrogate", "(I)C", &[Value::I(s2i)])?.i();
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setCharAt", "(IC)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l3a.clone();
s1i = l4i;
s2i = l6i;
s2i = rt.invoke(Call::Static, "java/lang/Character", "lowSurrogate", "(I)C", &[Value::I(s2i)])?.i();
rt.invoke(Call::Virtual, "java/lang/StringBuilder", "setCharAt", "(IC)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
pc = 132; continue 'run;
}
132 => {
l4i = l4i.wrapping_add(1i32);
pc = 12; continue 'run;
}
138 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.enter(crate::m1_org_spongepowered_configurate_core::c194::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "DASH_UNDERSCORE", "Ljava/util/regex/Pattern;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.init("org/spongepowered/configurate/util/NamingSchemes").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c194::m3, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/spongepowered/configurate/util/NamingSchemes$1")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("PASSTHROUGH"));
s3i = 0i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c190::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "PASSTHROUGH", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/util/NamingSchemes$2")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CAMEL_CASE"));
s3i = 1i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c191::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "CAMEL_CASE", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/util/NamingSchemes$3")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("SNAKE_CASE"));
s3i = 2i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c192::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "SNAKE_CASE", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/spongepowered/configurate/util/NamingSchemes$4")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LOWER_CASE_DASHED"));
s3i = 3i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c193::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "LOWER_CASE_DASHED", Value::R(s0a.clone()))?;
s0i = 4i32;
s0a = rt.new_ref_array("org/spongepowered/configurate/util/NamingSchemes", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "PASSTHROUGH", "Lorg/spongepowered/configurate/util/NamingSchemes;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "CAMEL_CASE", "Lorg/spongepowered/configurate/util/NamingSchemes;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "SNAKE_CASE", "Lorg/spongepowered/configurate/util/NamingSchemes;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("org/spongepowered/configurate/util/NamingSchemes", "LOWER_CASE_DASHED", "Lorg/spongepowered/configurate/util/NamingSchemes;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "$VALUES", Value::R(s0a.clone()))?;
s0a = Some(rt.intern(".[-_]."));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("org/spongepowered/configurate/util/NamingSchemes", "DASH_UNDERSCORE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/NamingSchemes",
    super_name: "java/lang/Enum",
    interfaces: &["org/spongepowered/configurate/util/NamingScheme"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "enforceLowerCaseSeparatorChar", descriptor: "(Ljava/lang/String;CC)Ljava/lang/String;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILorg/spongepowered/configurate/util/NamingSchemes$1;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "()Ljava/util/regex/Pattern;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "(Ljava/lang/String;CC)Ljava/lang/String;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "PASSTHROUGH", descriptor: "Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CAMEL_CASE", descriptor: "Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "SNAKE_CASE", descriptor: "Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LOWER_CASE_DASHED", descriptor: "Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "DASH_UNDERSCORE", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "UNDERSCORE", descriptor: "C", is_static: true, constant: Some(Constant::Int(95)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DASH", descriptor: "C", is_static: true, constant: Some(Constant::Int(45)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lorg/spongepowered/configurate/util/NamingSchemes;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4421, signature: Some("Ljava/lang/Enum<Lorg/spongepowered/configurate/util/NamingSchemes;>;Lorg/spongepowered/configurate/util/NamingScheme;"), annotations: &[] },
    record: &[],
};
