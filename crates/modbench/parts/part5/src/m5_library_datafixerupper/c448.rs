#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P1")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c315::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.new_object("com/mojang/datafixers/Products$P2")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c479::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P3")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
rt.enter(crate::m5_library_datafixerupper::c185::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P4")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
rt.enter(crate::m5_library_datafixerupper::c434::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P5")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
rt.enter(crate::m5_library_datafixerupper::c433::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P6")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
rt.enter(calcite_modkit::linked!("m5_library_datafixerupper::c478::m0"), &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P7")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
rt.enter(crate::m5_library_datafixerupper::c425::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P8")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
rt.enter(crate::m5_library_datafixerupper::c430::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P9")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
rt.enter(crate::m5_library_datafixerupper::c166::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P10")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
rt.enter(crate::m5_library_datafixerupper::c176::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P11")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
rt.enter(crate::m5_library_datafixerupper::c436::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
    l12a = args.get(12).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P12")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
s13a = l12a.clone();
rt.enter(crate::m5_library_datafixerupper::c328::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
    l12a = args.get(12).map_or(None, |value| value.r());
    l13a = args.get(13).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P13")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
s13a = l12a.clone();
s14a = l13a.clone();
rt.enter(crate::m5_library_datafixerupper::c184::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
    l12a = args.get(12).map_or(None, |value| value.r());
    l13a = args.get(13).map_or(None, |value| value.r());
    l14a = args.get(14).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P14")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
s13a = l12a.clone();
s14a = l13a.clone();
s15a = l14a.clone();
rt.enter(crate::m5_library_datafixerupper::c322::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
    l12a = args.get(12).map_or(None, |value| value.r());
    l13a = args.get(13).map_or(None, |value| value.r());
    l14a = args.get(14).map_or(None, |value| value.r());
    l15a = args.get(15).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P15")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
s13a = l12a.clone();
s14a = l13a.clone();
s15a = l14a.clone();
s16a = l15a.clone();
rt.enter(crate::m5_library_datafixerupper::c439::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone()), Value::R(s16a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l10a: Ref = None;
let mut l11a: Ref = None;
let mut l12a: Ref = None;
let mut l13a: Ref = None;
let mut l14a: Ref = None;
let mut l15a: Ref = None;
let mut l16a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut l8a: Ref = None;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
    l6a = args.get(6).map_or(None, |value| value.r());
    l7a = args.get(7).map_or(None, |value| value.r());
    l8a = args.get(8).map_or(None, |value| value.r());
    l9a = args.get(9).map_or(None, |value| value.r());
    l10a = args.get(10).map_or(None, |value| value.r());
    l11a = args.get(11).map_or(None, |value| value.r());
    l12a = args.get(12).map_or(None, |value| value.r());
    l13a = args.get(13).map_or(None, |value| value.r());
    l14a = args.get(14).map_or(None, |value| value.r());
    l15a = args.get(15).map_or(None, |value| value.r());
    l16a = args.get(16).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/Products$P16")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l2a.clone();
s4a = l3a.clone();
s5a = l4a.clone();
s6a = l5a.clone();
s7a = l6a.clone();
s8a = l7a.clone();
s9a = l8a.clone();
s10a = l9a.clone();
s11a = l10a.clone();
s12a = l11a.clone();
s13a = l12a.clone();
s14a = l13a.clone();
s15a = l14a.clone();
s16a = l15a.clone();
s17a = l16a.clone();
rt.enter(crate::m5_library_datafixerupper::c172::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone()), Value::R(s16a.clone()), Value::R(s17a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/kinds/Kind1",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/App"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "unbox", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/kinds/Kind1;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<F::Lcom/mojang/datafixers/kinds/K1;Proof::Lcom/mojang/datafixers/kinds/Kind1$Mu;>(Lcom/mojang/datafixers/kinds/App<TProof;TF;>;)Lcom/mojang/datafixers/kinds/Kind1<TF;TProof;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P1;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;)Lcom/mojang/datafixers/Products$P1<TF;TT1;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P2;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;)Lcom/mojang/datafixers/Products$P2<TF;TT1;TT2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P3;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;)Lcom/mojang/datafixers/Products$P3<TF;TT1;TT2;TT3;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P4;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;)Lcom/mojang/datafixers/Products$P4<TF;TT1;TT2;TT3;TT4;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P5;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;)Lcom/mojang/datafixers/Products$P5<TF;TT1;TT2;TT3;TT4;TT5;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P6;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;)Lcom/mojang/datafixers/Products$P6<TF;TT1;TT2;TT3;TT4;TT5;TT6;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P7;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;)Lcom/mojang/datafixers/Products$P7<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P8;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;)Lcom/mojang/datafixers/Products$P8<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P9;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;)Lcom/mojang/datafixers/Products$P9<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P10;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;)Lcom/mojang/datafixers/Products$P10<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P11;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;)Lcom/mojang/datafixers/Products$P11<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P12;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;Lcom/mojang/datafixers/kinds/App<TF;TT12;>;)Lcom/mojang/datafixers/Products$P12<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P13;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;Lcom/mojang/datafixers/kinds/App<TF;TT12;>;Lcom/mojang/datafixers/kinds/App<TF;TT13;>;)Lcom/mojang/datafixers/Products$P13<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P14;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;Lcom/mojang/datafixers/kinds/App<TF;TT12;>;Lcom/mojang/datafixers/kinds/App<TF;TT13;>;Lcom/mojang/datafixers/kinds/App<TF;TT14;>;)Lcom/mojang/datafixers/Products$P14<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P15;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;T15:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;Lcom/mojang/datafixers/kinds/App<TF;TT12;>;Lcom/mojang/datafixers/kinds/App<TF;TT13;>;Lcom/mojang/datafixers/kinds/App<TF;TT14;>;Lcom/mojang/datafixers/kinds/App<TF;TT15;>;)Lcom/mojang/datafixers/Products$P15<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "group", descriptor: "(Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/Products$P16;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;T15:Ljava/lang/Object;T16:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<TF;TT1;>;Lcom/mojang/datafixers/kinds/App<TF;TT2;>;Lcom/mojang/datafixers/kinds/App<TF;TT3;>;Lcom/mojang/datafixers/kinds/App<TF;TT4;>;Lcom/mojang/datafixers/kinds/App<TF;TT5;>;Lcom/mojang/datafixers/kinds/App<TF;TT6;>;Lcom/mojang/datafixers/kinds/App<TF;TT7;>;Lcom/mojang/datafixers/kinds/App<TF;TT8;>;Lcom/mojang/datafixers/kinds/App<TF;TT9;>;Lcom/mojang/datafixers/kinds/App<TF;TT10;>;Lcom/mojang/datafixers/kinds/App<TF;TT11;>;Lcom/mojang/datafixers/kinds/App<TF;TT12;>;Lcom/mojang/datafixers/kinds/App<TF;TT13;>;Lcom/mojang/datafixers/kinds/App<TF;TT14;>;Lcom/mojang/datafixers/kinds/App<TF;TT15;>;Lcom/mojang/datafixers/kinds/App<TF;TT16;>;)Lcom/mojang/datafixers/Products$P16<TF;TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<F::Lcom/mojang/datafixers/kinds/K1;Mu::Lcom/mojang/datafixers/kinds/Kind1$Mu;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/App<TMu;TF;>;"), annotations: &[] },
    record: &[],
};
