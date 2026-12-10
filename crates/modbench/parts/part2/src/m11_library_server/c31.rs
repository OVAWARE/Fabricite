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
s0a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "$VALUES", "[Lnet/minecraft/core/Direction$AxisDirection;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lnet/minecraft/core/Direction$AxisDirection;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/core/Direction$AxisDirection;")?;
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
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4a = args.get(4).map_or(None, |value| value.r());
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
rt.put_field("net/minecraft/core/Direction$AxisDirection", "step", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("net/minecraft/core/Direction$AxisDirection", "name", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/core/Direction$AxisDirection", "step", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction$AxisDirection", "name", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction$AxisDirection", "name", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 13; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
pc = 16; continue 'run;
}
13 => {
s0a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
pc = 16; continue 'run;
}
16 => {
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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("net/minecraft/core/Direction$AxisDirection", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", "Lnet/minecraft/core/Direction$AxisDirection;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Direction$AxisDirection")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("POSITIVE"));
s3i = 0i32;
s4i = 1i32;
s5a = Some(rt.intern("Towards positive"));
rt.enter(crate::m11_library_server::c31::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone())])?;
rt.put_static("net/minecraft/core/Direction$AxisDirection", "POSITIVE", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction$AxisDirection")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NEGATIVE"));
s3i = 1i32;
s4i = -1i32;
s5a = Some(rt.intern("Towards negative"));
rt.enter(crate::m11_library_server::c31::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::R(s5a.clone())])?;
rt.put_static("net/minecraft/core/Direction$AxisDirection", "NEGATIVE", Value::R(s0a.clone()))?;
s0a = rt.init("net/minecraft/core/Direction$AxisDirection").and_then(|()| rt.enter(crate::m11_library_server::c31::m7, &[]))?.r();
rt.put_static("net/minecraft/core/Direction$AxisDirection", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/Direction$AxisDirection",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;IILjava/lang/String;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("(ILjava/lang/String;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getStep", descriptor: "()I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "opposite", descriptor: "()Lnet/minecraft/core/Direction$AxisDirection;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "POSITIVE", descriptor: "Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NEGATIVE", descriptor: "Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "step", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lnet/minecraft/core/Direction$AxisDirection;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lnet/minecraft/core/Direction$AxisDirection;>;"), annotations: &[] },
    record: &[],
};
