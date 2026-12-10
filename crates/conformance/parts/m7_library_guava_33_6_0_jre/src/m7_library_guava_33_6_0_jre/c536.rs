#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 461845907i64;
s1i = l0i;
s1j = s1i as i64;
s2j = -862048943i64;
s1j = s1j.wrapping_mul(s2j);
s1i = s1j as i32;
s2i = 15i32;
s1i = rt.invoke(Call::Static, "java/lang/Integer", "rotateLeft", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
s1j = s1i as i64;
s0j = s0j.wrapping_mul(s1j);
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 8; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
pc = 12; continue 'run;
}
8 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = 12; continue 'run;
}
12 => {
s0i = rt.init("com/google/common/collect/Hashing").and_then(|()| rt.enter(crate::m7_library_guava_33_6_0_jre::c536::m1, &[Value::I(s0i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1d: f64 = 0f64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2d: f64 = 0f64;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1d = args.get(1).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = 2i32;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l0i = s0i;
s0i = l0i;
s0i = rt.invoke(Call::Static, "java/lang/Integer", "highestOneBit", "(I)I", &[Value::I(s0i)])?.i();
l3i = s0i;
s0i = l0i;
s1d = l1d;
s2i = l3i;
s2d = s2i as f64;
s1d = s1d * s2d;
s1i = s1d as i32;
if s0i <= s1i { pc = 35; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l3i;
s1i = 1i32;
s0i = s0i.wrapping_shl(s1i as u32);
l3i = s0i;
s0i = l3i;
if s0i <= 0 { pc = 32; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
pc = 34; continue 'run;
}
32 => {
s0i = 1073741824i32;
pc = 34; continue 'run;
}
34 => {
return Ok(Value::I(s0i));
}
35 => {
s0i = l3i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Hashing",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smear", descriptor: "(I)I", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smearedHash", descriptor: "(Ljava/lang/Object;)I", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closedTableSize", descriptor: "(ID)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "needsResizing", descriptor: "(IID)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "C1", descriptor: "J", is_static: true, constant: Some(Constant::Long(-862048943)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "C2", descriptor: "J", is_static: true, constant: Some(Constant::Long(461845907)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_TABLE_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(1073741824)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
