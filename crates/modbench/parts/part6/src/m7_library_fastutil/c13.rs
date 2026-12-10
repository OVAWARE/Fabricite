#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s1i = -1640531527i32;
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
s1i = l1i;
s2i = 16i32;
s1i = ((s1i as u32).wrapping_shr(s2i as u32)) as i32;
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
    l0f = args.get(0).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0f = l0f;
s0i = rt.invoke(Call::Static, "java/lang/Float", "floatToRawIntBits", "(F)I", &[Value::F(s0f)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l0j;
s1j = l0j;
s2i = 32i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
s1i = 32i32;
s2i = l0i;
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s2i = rt.invoke(Call::Static, "java/lang/Integer", "numberOfLeadingZeros", "(I)I", &[Value::I(s2i)])?.i();
s1i = s1i.wrapping_sub(s2i);
s0i = s0i.wrapping_shl(s1i as u32);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0j: i64 = 0i64;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
    l0j = args.get(0).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 1i64;
s1i = 64i32;
s2j = l0j;
s3j = 1i64;
s2j = s2j.wrapping_sub(s3j);
s2i = rt.invoke(Call::Static, "java/lang/Long", "numberOfLeadingZeros", "(J)I", &[Value::J(s2j)])?.i();
s1i = s1i.wrapping_sub(s2i);
s0j = s0j.wrapping_shl(s1i as u32);
return Ok(Value::J(s0j));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1f: f32 = 0f32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
s0d = s0i as f64;
s1f = l1f;
s1d = s1f as f64;
s0d = s0d * s1d;
s0d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s0d)])?.d();
s0i = s0d as i32;
s1i = l0i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1f: f32 = 0f32;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2d: f64 = 0f64;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3f: f32 = 0f32;
let mut s3i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1f = args.get(1).map_or(0f32, |value| value.f());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = 2i64;
s1i = l0i;
s1d = s1i as f64;
s2f = l1f;
s2d = s2f as f64;
s1d = s1d / s2d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "ceil", "(D)D", &[Value::D(s1d)])?.d();
s1j = s1d as i64;
s1j = rt.init("it/unimi/dsi/fastutil/HashCommon").and_then(|()| rt.enter(crate::m7_library_fastutil::c13::m11, &[Value::J(s1j)]))?.j();
s0j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
l2j = s0j;
s0j = l2j;
s1j = 1073741824i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 68; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Too large ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l0i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" expected elements with load factor "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3f = l1f;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(F)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::F(s3f)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
68 => {
s0j = l2j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/HashCommon",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "murmurHash3", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "murmurHash3", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mix", descriptor: "(I)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invMix", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mix", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "invMix", descriptor: "(J)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "float2int", descriptor: "(F)I", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "double2int", descriptor: "(D)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "long2int", descriptor: "(J)I", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextPowerOfTwo", descriptor: "(I)I", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextPowerOfTwo", descriptor: "(J)J", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxFill", descriptor: "(IF)I", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "maxFill", descriptor: "(JF)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "arraySize", descriptor: "(IF)I", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "bigArraySize", descriptor: "(JF)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INT_PHI", descriptor: "I", is_static: true, constant: Some(Constant::Int(-1640531527)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "INV_INT_PHI", descriptor: "I", is_static: true, constant: Some(Constant::Int(340573321)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LONG_PHI", descriptor: "J", is_static: true, constant: Some(Constant::Long(-7046029254386353131)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "INV_LONG_PHI", descriptor: "J", is_static: true, constant: Some(Constant::Long(-1018231460777725123)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
