#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Record", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/datafixers/Products$P2", "t1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/datafixers/Products$P2", "t2", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P3")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c185::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P4")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c434::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P5")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P3", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P3", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P3", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c433::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P6")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P4", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P4", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P4", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P4", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
rt.enter(crate::m5_library_datafixerupper::c478::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P7")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P5", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P5", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P5", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P5", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P5", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c425::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P8")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P6", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P6", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P6", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P6", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P6", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P6", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c430::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P9")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P7", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P7", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P7", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P7", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P7", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P7", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P7", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c166::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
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
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P10")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P8", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P8", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P8", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P8", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P8", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P8", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P8", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P8", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c176::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P11")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P9", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P9", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P9", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P9", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P9", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P9", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P9", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P9", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P9", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c436::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P12")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P10", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P10", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P10", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P10", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P10", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P10", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P10", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P10", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P10", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
s13a = l1a.clone();
s13a = rt.get_field("com/mojang/datafixers/Products$P10", "t10", "Lcom/mojang/datafixers/kinds/App;", &s13a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c328::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s14a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P13")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P11", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P11", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P11", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P11", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P11", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P11", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P11", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P11", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P11", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
s13a = l1a.clone();
s13a = rt.get_field("com/mojang/datafixers/Products$P11", "t10", "Lcom/mojang/datafixers/kinds/App;", &s13a)?.r();
s14a = l1a.clone();
s14a = rt.get_field("com/mojang/datafixers/Products$P11", "t11", "Lcom/mojang/datafixers/kinds/App;", &s14a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c184::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s14a: Ref = None;
let mut s15a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P14")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P12", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P12", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P12", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P12", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P12", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P12", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P12", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P12", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P12", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
s13a = l1a.clone();
s13a = rt.get_field("com/mojang/datafixers/Products$P12", "t10", "Lcom/mojang/datafixers/kinds/App;", &s13a)?.r();
s14a = l1a.clone();
s14a = rt.get_field("com/mojang/datafixers/Products$P12", "t11", "Lcom/mojang/datafixers/kinds/App;", &s14a)?.r();
s15a = l1a.clone();
s15a = rt.get_field("com/mojang/datafixers/Products$P12", "t12", "Lcom/mojang/datafixers/kinds/App;", &s15a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c322::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s14a: Ref = None;
let mut s15a: Ref = None;
let mut s16a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P15")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P13", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P13", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P13", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P13", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P13", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P13", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P13", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P13", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P13", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
s13a = l1a.clone();
s13a = rt.get_field("com/mojang/datafixers/Products$P13", "t10", "Lcom/mojang/datafixers/kinds/App;", &s13a)?.r();
s14a = l1a.clone();
s14a = rt.get_field("com/mojang/datafixers/Products$P13", "t11", "Lcom/mojang/datafixers/kinds/App;", &s14a)?.r();
s15a = l1a.clone();
s15a = rt.get_field("com/mojang/datafixers/Products$P13", "t12", "Lcom/mojang/datafixers/kinds/App;", &s15a)?.r();
s16a = l1a.clone();
s16a = rt.get_field("com/mojang/datafixers/Products$P13", "t13", "Lcom/mojang/datafixers/kinds/App;", &s16a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c439::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone()), Value::R(s16a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s10a: Ref = None;
let mut s11a: Ref = None;
let mut s12a: Ref = None;
let mut s13a: Ref = None;
let mut s14a: Ref = None;
let mut s15a: Ref = None;
let mut s16a: Ref = None;
let mut s17a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s7a: Ref = None;
let mut s8a: Ref = None;
let mut s9a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P16")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s4a = l1a.clone();
s4a = rt.get_field("com/mojang/datafixers/Products$P14", "t1", "Lcom/mojang/datafixers/kinds/App;", &s4a)?.r();
s5a = l1a.clone();
s5a = rt.get_field("com/mojang/datafixers/Products$P14", "t2", "Lcom/mojang/datafixers/kinds/App;", &s5a)?.r();
s6a = l1a.clone();
s6a = rt.get_field("com/mojang/datafixers/Products$P14", "t3", "Lcom/mojang/datafixers/kinds/App;", &s6a)?.r();
s7a = l1a.clone();
s7a = rt.get_field("com/mojang/datafixers/Products$P14", "t4", "Lcom/mojang/datafixers/kinds/App;", &s7a)?.r();
s8a = l1a.clone();
s8a = rt.get_field("com/mojang/datafixers/Products$P14", "t5", "Lcom/mojang/datafixers/kinds/App;", &s8a)?.r();
s9a = l1a.clone();
s9a = rt.get_field("com/mojang/datafixers/Products$P14", "t6", "Lcom/mojang/datafixers/kinds/App;", &s9a)?.r();
s10a = l1a.clone();
s10a = rt.get_field("com/mojang/datafixers/Products$P14", "t7", "Lcom/mojang/datafixers/kinds/App;", &s10a)?.r();
s11a = l1a.clone();
s11a = rt.get_field("com/mojang/datafixers/Products$P14", "t8", "Lcom/mojang/datafixers/kinds/App;", &s11a)?.r();
s12a = l1a.clone();
s12a = rt.get_field("com/mojang/datafixers/Products$P14", "t9", "Lcom/mojang/datafixers/kinds/App;", &s12a)?.r();
s13a = l1a.clone();
s13a = rt.get_field("com/mojang/datafixers/Products$P14", "t10", "Lcom/mojang/datafixers/kinds/App;", &s13a)?.r();
s14a = l1a.clone();
s14a = rt.get_field("com/mojang/datafixers/Products$P14", "t11", "Lcom/mojang/datafixers/kinds/App;", &s14a)?.r();
s15a = l1a.clone();
s15a = rt.get_field("com/mojang/datafixers/Products$P14", "t12", "Lcom/mojang/datafixers/kinds/App;", &s15a)?.r();
s16a = l1a.clone();
s16a = rt.get_field("com/mojang/datafixers/Products$P14", "t13", "Lcom/mojang/datafixers/kinds/App;", &s16a)?.r();
s17a = l1a.clone();
s17a = rt.get_field("com/mojang/datafixers/Products$P14", "t14", "Lcom/mojang/datafixers/kinds/App;", &s17a)?.r();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c172::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone()), Value::R(s16a.clone()), Value::R(s17a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l1a.clone();
s3a = l2a.clone();
s2a = rt.invoke(Call::Interface, "com/mojang/datafixers/kinds/Applicative", "point", "(Ljava/lang/Object;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/Products$P2", "apply", "(Lcom/mojang/datafixers/kinds/Applicative;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s3a)?.r();
s0a = rt.invoke(Call::Interface, "com/mojang/datafixers/kinds/Applicative", "ap2", "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = calcite_modkit::jdk::record_method(rt, "toString", &["t1", "t2"], &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = calcite_modkit::jdk::record_method(rt, "hashCode", &["t1", "t2"], &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = calcite_modkit::jdk::record_method(rt, "equals", &["t1", "t2"], &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/Products$P2", "t1", "Lcom/mojang/datafixers/kinds/App;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/Products$P2", "t2", "Lcom/mojang/datafixers/kinds/App;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/Products$P2",
    super_name: "java/lang/Record",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P3;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT3;>;)Lcom/mojang/datafixers/Products$P3<TF;TT1;TT2;TT3;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P2;)Lcom/mojang/datafixers/Products$P4;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P2<TF;TT3;TT4;>;)Lcom/mojang/datafixers/Products$P4<TF;TT1;TT2;TT3;TT4;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P3;)Lcom/mojang/datafixers/Products$P5;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P3<TF;TT3;TT4;TT5;>;)Lcom/mojang/datafixers/Products$P5<TF;TT1;TT2;TT3;TT4;TT5;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P4;)Lcom/mojang/datafixers/Products$P6;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P4<TF;TT3;TT4;TT5;TT6;>;)Lcom/mojang/datafixers/Products$P6<TF;TT1;TT2;TT3;TT4;TT5;TT6;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P5;)Lcom/mojang/datafixers/Products$P7;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P5<TF;TT3;TT4;TT5;TT6;TT7;>;)Lcom/mojang/datafixers/Products$P7<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P6;)Lcom/mojang/datafixers/Products$P8;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P6<TF;TT3;TT4;TT5;TT6;TT7;TT8;>;)Lcom/mojang/datafixers/Products$P8<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P7;)Lcom/mojang/datafixers/Products$P9;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P7<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;>;)Lcom/mojang/datafixers/Products$P9<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P8;)Lcom/mojang/datafixers/Products$P10;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P8<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;>;)Lcom/mojang/datafixers/Products$P10<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P9;)Lcom/mojang/datafixers/Products$P11;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P9<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;>;)Lcom/mojang/datafixers/Products$P11<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P10;)Lcom/mojang/datafixers/Products$P12;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P10<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;>;)Lcom/mojang/datafixers/Products$P12<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P11;)Lcom/mojang/datafixers/Products$P13;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P11<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;>;)Lcom/mojang/datafixers/Products$P13<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P12;)Lcom/mojang/datafixers/Products$P14;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P12<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;>;)Lcom/mojang/datafixers/Products$P14<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P13;)Lcom/mojang/datafixers/Products$P15;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;T15:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P13<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;>;)Lcom/mojang/datafixers/Products$P15<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "and", descriptor: "(Lcom/mojang/datafixers/Products$P14;)Lcom/mojang/datafixers/Products$P16;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;T15:Ljava/lang/Object;T16:Ljava/lang/Object;>(Lcom/mojang/datafixers/Products$P14<TF;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;>;)Lcom/mojang/datafixers/Products$P16<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "apply", descriptor: "(Lcom/mojang/datafixers/kinds/Applicative;Ljava/util/function/BiFunction;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/Applicative<TF;*>;Ljava/util/function/BiFunction<TT1;TT2;TR;>;)Lcom/mojang/datafixers/kinds/App<TF;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "apply", descriptor: "(Lcom/mojang/datafixers/kinds/Applicative;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/Applicative<TF;*>;Lcom/mojang/datafixers/kinds/App<TF;Ljava/util/function/BiFunction<TT1;TT2;TR;>;>;)Lcom/mojang/datafixers/kinds/App<TF;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "t1", descriptor: "()Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/kinds/App<TF;TT1;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "t2", descriptor: "()Lcom/mojang/datafixers/kinds/App;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/kinds/App<TF;TT2;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "t1", descriptor: "Lcom/mojang/datafixers/kinds/App;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/datafixers/kinds/App<TF;TT1;>;"), annotations: &[] } }, FieldInfo { name: "t2", descriptor: "Lcom/mojang/datafixers/kinds/App;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/mojang/datafixers/kinds/App<TF;TT2;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<F::Lcom/mojang/datafixers/kinds/K1;T1:Ljava/lang/Object;T2:Ljava/lang/Object;>Ljava/lang/Record;"), annotations: &[] },
    record: &[("t1", "Lcom/mojang/datafixers/kinds/App;", Some("Lcom/mojang/datafixers/kinds/App<TF;TT1;>;")), ("t2", "Lcom/mojang/datafixers/kinds/App;", Some("Lcom/mojang/datafixers/kinds/App<TF;TT2;>;"))],
};
