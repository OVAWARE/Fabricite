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
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
pc = 16; continue 'run;
}
16 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 63; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1i = l3i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l5i = s0i;
s0i = l5i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isUpperCase", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 37; continue 'run;
}
37 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = l2a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 50; continue 'run;
}
50 => {
s0a = l2a.clone();
s1i = l5i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 16; continue 'run;
}
63 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = 0i32;
l2i = s0i;
pc = 7; continue 'run;
}
7 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 109; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l3i = s0i;
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isLetter", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 103; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "isUpperCase", "(C)Z", &[Value::I(s0i)])?.i();
if s0i == 0 { pc = 34; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0i = l3i;
s0i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(C)C", &[Value::I(s0i)])?.i();
l4i = s0i;
s0i = l2i;
if s0i != 0 { pc = 68; continue 'run; }
pc = 44; continue 'run;
}
44 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s2i = 1i32;
s1a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
68 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s2i = 0i32;
s3i = l2i;
s1a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = l4i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = l0a.clone();
s2i = l2i;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
103 => {
l2i = l2i.wrapping_add(1i32);
pc = 7; continue 'run;
}
109 => {
s0a = l0a.clone();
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 7i32;
s0a = rt.new_ref_array("com/google/gson/FieldNamingPolicy", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "IDENTITY", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "UPPER_CAMEL_CASE", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "UPPER_CAMEL_CASE_WITH_SPACES", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "UPPER_CASE_WITH_UNDERSCORES", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_UNDERSCORES", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_DASHES", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_DOTS", "Lcom/google/gson/FieldNamingPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m5_library_gson::c9::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$1")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("IDENTITY"));
s3i = 0i32;
rt.enter(crate::m5_library_gson::c2::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "IDENTITY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$2")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UPPER_CAMEL_CASE"));
s3i = 1i32;
rt.enter(crate::m5_library_gson::c3::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "UPPER_CAMEL_CASE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$3")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UPPER_CAMEL_CASE_WITH_SPACES"));
s3i = 2i32;
rt.enter(crate::m5_library_gson::c4::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "UPPER_CAMEL_CASE_WITH_SPACES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$4")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UPPER_CASE_WITH_UNDERSCORES"));
s3i = 3i32;
rt.enter(crate::m5_library_gson::c5::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "UPPER_CASE_WITH_UNDERSCORES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$5")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LOWER_CASE_WITH_UNDERSCORES"));
s3i = 4i32;
rt.enter(crate::m5_library_gson::c6::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_UNDERSCORES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$6")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LOWER_CASE_WITH_DASHES"));
s3i = 5i32;
rt.enter(crate::m5_library_gson::c7::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_DASHES", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/FieldNamingPolicy$7")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LOWER_CASE_WITH_DOTS"));
s3i = 6i32;
rt.enter(crate::m5_library_gson::c8::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/FieldNamingPolicy", "LOWER_CASE_WITH_DOTS", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/gson/FieldNamingPolicy").and_then(|()| rt.enter(crate::m5_library_gson::c9::m5, &[]))?.r();
rt.put_static("com/google/gson/FieldNamingPolicy", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/FieldNamingPolicy",
    super_name: "java/lang/Enum",
    interfaces: &["com/google/gson/FieldNamingStrategy"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/google/gson/FieldNamingPolicy;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/google/gson/FieldNamingPolicy;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "separateCamelCase", descriptor: "(Ljava/lang/String;C)Ljava/lang/String;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "upperCaseFirstLetter", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lcom/google/gson/FieldNamingPolicy;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILcom/google/gson/FieldNamingPolicy$1;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "IDENTITY", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "UPPER_CAMEL_CASE", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "UPPER_CAMEL_CASE_WITH_SPACES", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "UPPER_CASE_WITH_UNDERSCORES", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LOWER_CASE_WITH_UNDERSCORES", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LOWER_CASE_WITH_DASHES", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LOWER_CASE_WITH_DOTS", descriptor: "Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/google/gson/FieldNamingPolicy;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4421, signature: Some("Ljava/lang/Enum<Lcom/google/gson/FieldNamingPolicy;>;Lcom/google/gson/FieldNamingStrategy;"), annotations: &[] },
    record: &[],
};
