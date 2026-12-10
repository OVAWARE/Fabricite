#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/common/collect/BoundType", "$VALUES", "[Lcom/google/common/collect/BoundType;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/google/common/collect/BoundType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/google/common/collect/BoundType;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("com/google/common/collect/BoundType", "inclusive", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i == 0 { pc = 10; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.get_static("com/google/common/collect/BoundType", "CLOSED", "Lcom/google/common/collect/BoundType;")?.r();
pc = 13; continue 'run;
}
10 => {
s0a = rt.get_static("com/google/common/collect/BoundType", "OPEN", "Lcom/google/common/collect/BoundType;")?.r();
pc = 13; continue 'run;
}
13 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("com/google/common/collect/BoundType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/google/common/collect/BoundType", "OPEN", "Lcom/google/common/collect/BoundType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/google/common/collect/BoundType", "CLOSED", "Lcom/google/common/collect/BoundType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/BoundType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("OPEN"));
s3i = 0i32;
s4i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c357::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("com/google/common/collect/BoundType", "OPEN", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/collect/BoundType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CLOSED"));
s3i = 1i32;
s4i = 1i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c357::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("com/google/common/collect/BoundType", "CLOSED", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/common/collect/BoundType").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c357::m4, &[]))?.r();
rt.put_static("com/google/common/collect/BoundType", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/BoundType",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/google/common/collect/BoundType;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/google/common/collect/BoundType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;IZ)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(Z)V"), annotations: &[] }, default: None },
        MethodInfo { name: "forBoolean", descriptor: "(Z)Lcom/google/common/collect/BoundType;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lcom/google/common/collect/BoundType;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "OPEN", descriptor: "Lcom/google/common/collect/BoundType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CLOSED", descriptor: "Lcom/google/common/collect/BoundType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "inclusive", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/google/common/collect/BoundType;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lcom/google/common/collect/BoundType;>;"), annotations: &[] },
    record: &[],
};
