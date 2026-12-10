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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 4i32;
s0a = rt.new_ref_array("com/google/gson/ToNumberPolicy", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/google/gson/ToNumberPolicy", "DOUBLE", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/google/gson/ToNumberPolicy", "LAZILY_PARSED_NUMBER", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/google/gson/ToNumberPolicy", "LONG_OR_DOUBLE", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/google/gson/ToNumberPolicy", "BIG_DECIMAL", "Lcom/google/gson/ToNumberPolicy;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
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
rt.enter(crate::m5_library_gson::c44::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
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
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/gson/ToNumberPolicy$1")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("DOUBLE"));
s3i = 0i32;
rt.enter(crate::m5_library_gson::c40::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/ToNumberPolicy", "DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/ToNumberPolicy$2")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LAZILY_PARSED_NUMBER"));
s3i = 1i32;
rt.enter(crate::m5_library_gson::c41::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/ToNumberPolicy", "LAZILY_PARSED_NUMBER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/ToNumberPolicy$3")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("LONG_OR_DOUBLE"));
s3i = 2i32;
rt.enter(crate::m5_library_gson::c42::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/ToNumberPolicy", "LONG_OR_DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/ToNumberPolicy$4")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("BIG_DECIMAL"));
s3i = 3i32;
rt.enter(crate::m5_library_gson::c43::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/gson/ToNumberPolicy", "BIG_DECIMAL", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/gson/ToNumberPolicy").and_then(|()| rt.enter(crate::m5_library_gson::c44::m3, &[]))?.r();
rt.put_static("com/google/gson/ToNumberPolicy", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/ToNumberPolicy",
    super_name: "java/lang/Enum",
    interfaces: &["com/google/gson/ToNumberStrategy"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/google/gson/ToNumberPolicy;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/google/gson/ToNumberPolicy;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lcom/google/gson/ToNumberPolicy;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILcom/google/gson/ToNumberPolicy$1;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DOUBLE", descriptor: "Lcom/google/gson/ToNumberPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LAZILY_PARSED_NUMBER", descriptor: "Lcom/google/gson/ToNumberPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "LONG_OR_DOUBLE", descriptor: "Lcom/google/gson/ToNumberPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "BIG_DECIMAL", descriptor: "Lcom/google/gson/ToNumberPolicy;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/google/gson/ToNumberPolicy;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4421, signature: Some("Ljava/lang/Enum<Lcom/google/gson/ToNumberPolicy;>;Lcom/google/gson/ToNumberStrategy;"), annotations: &[] },
    record: &[],
};
