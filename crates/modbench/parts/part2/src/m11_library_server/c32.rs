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
s0a = rt.get_static("net/minecraft/core/Direction$Plane", "$VALUES", "[Lnet/minecraft/core/Direction$Plane;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lnet/minecraft/core/Direction$Plane;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lnet/minecraft/core/Direction$Plane;")?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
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
s1a = l3a.clone();
rt.put_field("net/minecraft/core/Direction$Plane", "faces", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("net/minecraft/core/Direction$Plane", "axis", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "faces", "[Lnet/minecraft/core/Direction;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m72, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/core/Direction")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "axis", "[Lnet/minecraft/core/Direction$Axis;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m72, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "net/minecraft/core/Direction$Axis")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 19; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction", "getAxis", "()Lnet/minecraft/core/Direction$Axis;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "getPlane", "()Lnet/minecraft/core/Direction$Plane;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = 1i32;
pc = 20; continue 'run;
}
19 => {
s0i = 0i32;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "faces", "[Lnet/minecraft/core/Direction;", &s0a)?.r();
s0a = rt.init("com/google/common/collect/Iterators").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c679::m50"), &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "faces", "[Lnet/minecraft/core/Direction;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "stream", "([Ljava/lang/Object;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "faces", "[Lnet/minecraft/core/Direction;", &s0a)?.r();
s1a = l1a.clone();
s0a = rt.init("net/minecraft/util/Util").and_then(|()| rt.enter(crate::m11_library_server::c604::m98, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/core/Direction$Plane", "faces", "[Lnet/minecraft/core/Direction;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "net/minecraft/core/Direction")?;
s0i = rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Plane", "test", "(Lnet/minecraft/core/Direction;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_ref_array("net/minecraft/core/Direction$Plane", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("net/minecraft/core/Direction$Plane", "HORIZONTAL", "Lnet/minecraft/core/Direction$Plane;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/core/Direction$Plane", "VERTICAL", "Lnet/minecraft/core/Direction$Plane;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6a: Ref = None;
let mut s6i: i32 = 0i32;
let mut s7a: Ref = None;
let mut s7i: i32 = 0i32;
let mut s8a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/core/Direction$Plane")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("HORIZONTAL"));
s3i = 0i32;
s4i = 4i32;
s4a = rt.new_ref_array("net/minecraft/core/Direction", s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7a = rt.get_static("net/minecraft/core/Direction", "NORTH", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 1i32;
s7a = rt.get_static("net/minecraft/core/Direction", "EAST", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 2i32;
s7a = rt.get_static("net/minecraft/core/Direction", "SOUTH", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 3i32;
s7a = rt.get_static("net/minecraft/core/Direction", "WEST", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5i = 2i32;
s5a = rt.new_ref_array("net/minecraft/core/Direction$Axis", s5i)?;
s6a = s5a.clone(); 
s7i = 0i32;
s8a = rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;")?.r();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
s6a = s5a.clone(); 
s7i = 1i32;
s8a = rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;")?.r();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
rt.enter(crate::m11_library_server::c32::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.put_static("net/minecraft/core/Direction$Plane", "HORIZONTAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/core/Direction$Plane")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("VERTICAL"));
s3i = 1i32;
s4i = 2i32;
s4a = rt.new_ref_array("net/minecraft/core/Direction", s4i)?;
s5a = s4a.clone(); 
s6i = 0i32;
s7a = rt.get_static("net/minecraft/core/Direction", "UP", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5a = s4a.clone(); 
s6i = 1i32;
s7a = rt.get_static("net/minecraft/core/Direction", "DOWN", "Lnet/minecraft/core/Direction;")?.r();
rt.array_store(&s5a, s6i, Value::R(s7a.clone()))?;
s5i = 1i32;
s5a = rt.new_ref_array("net/minecraft/core/Direction$Axis", s5i)?;
s6a = s5a.clone(); 
s7i = 0i32;
s8a = rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;")?.r();
rt.array_store(&s6a, s7i, Value::R(s8a.clone()))?;
rt.enter(crate::m11_library_server::c32::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
rt.put_static("net/minecraft/core/Direction$Plane", "VERTICAL", Value::R(s0a.clone()))?;
s0a = rt.init("net/minecraft/core/Direction$Plane").and_then(|()| rt.enter(crate::m11_library_server::c32::m11, &[]))?.r();
rt.put_static("net/minecraft/core/Direction$Plane", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/Direction$Plane",
    super_name: "java/lang/Enum",
    interfaces: &["java/util/function/Predicate", "java/lang/Iterable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lnet/minecraft/core/Direction$Plane;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lnet/minecraft/core/Direction$Plane;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I[Lnet/minecraft/core/Direction;[Lnet/minecraft/core/Direction$Axis;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("([Lnet/minecraft/core/Direction;[Lnet/minecraft/core/Direction$Axis;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getRandomDirection", descriptor: "(Lnet/minecraft/util/RandomSource;)Lnet/minecraft/core/Direction;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getRandomAxis", descriptor: "(Lnet/minecraft/util/RandomSource;)Lnet/minecraft/core/Direction$Axis;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "test", descriptor: "(Lnet/minecraft/core/Direction;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "shuffledCopy", descriptor: "(Lnet/minecraft/util/RandomSource;)Ljava/util/List;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/util/RandomSource;)Ljava/util/List<Lnet/minecraft/core/Direction;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "length", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "test", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lnet/minecraft/core/Direction$Plane;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "HORIZONTAL", descriptor: "Lnet/minecraft/core/Direction$Plane;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "VERTICAL", descriptor: "Lnet/minecraft/core/Direction$Plane;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "faces", descriptor: "[Lnet/minecraft/core/Direction;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "axis", descriptor: "[Lnet/minecraft/core/Direction$Axis;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lnet/minecraft/core/Direction$Plane;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4031, signature: Some("Ljava/lang/Enum<Lnet/minecraft/core/Direction$Plane;>;Ljava/util/function/Predicate<Lnet/minecraft/core/Direction;>;Ljava/lang/Iterable<Lnet/minecraft/core/Direction;>;"), annotations: &[] },
    record: &[],
};
