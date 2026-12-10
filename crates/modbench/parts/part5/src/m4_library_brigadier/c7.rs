#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DOUBLE_TOO_SMALL", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DOUBLE_TOO_BIG", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "FLOAT_TOO_SMALL", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "FLOAT_TOO_BIG", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "INTEGER_TOO_SMALL", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "INTEGER_TOO_BIG", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LONG_TOO_SMALL", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LONG_TOO_BIG", "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LITERAL_INCORRECT", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_START_OF_QUOTE", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_END_OF_QUOTE", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_ESCAPE", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_BOOL", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_INT", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_INT", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_LONG", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_LONG", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_DOUBLE", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_DOUBLE", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_FLOAT", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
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
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_FLOAT", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_BOOL", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_SYMBOL", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_UNKNOWN_COMMAND", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_UNKNOWN_ARGUMENT", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_EXPECTED_ARGUMENT_SEPARATOR", "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_PARSE_EXCEPTION", "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Could not parse command: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid float '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid double '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m32(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid long '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m33(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid integer '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m34(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid bool, expected true or false but found '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("'"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m35(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Invalid escape sequence '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' in quoted string"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m36(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Expected literal "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Long must not be more than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Long must not be less than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Integer must not be more than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Integer must not be less than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Float must not be more than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m42(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Float must not be less than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m43(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Double must not be more than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m44(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Double must not be less than "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", found "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m45(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m44, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DOUBLE_TOO_SMALL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m43, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DOUBLE_TOO_BIG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m42, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "FLOAT_TOO_SMALL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m41, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "FLOAT_TOO_BIG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m40, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "INTEGER_TOO_SMALL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m39, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "INTEGER_TOO_BIG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m38, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LONG_TOO_SMALL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("com/mojang/brigadier/exceptions/Dynamic2CommandExceptionType$Function", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", Target::Mod { code: crate::m4_library_brigadier::c7::m37, descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c15::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LONG_TOO_BIG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m36, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "LITERAL_INCORRECT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected quote to start a string"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_START_OF_QUOTE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Unclosed quoted string"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_END_OF_QUOTE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m35, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_ESCAPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m34, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_BOOL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m33, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_INT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected integer"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_INT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m32, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_LONG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected long"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_LONG", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m31, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected double"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_DOUBLE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m30, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_INVALID_FLOAT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected float"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_FLOAT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected bool"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_BOOL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m29, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "READER_EXPECTED_SYMBOL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Unknown command"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_UNKNOWN_COMMAND", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Incorrect argument for command"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_UNKNOWN_ARGUMENT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.new_object("com/mojang/brigadier/LiteralMessage")?;
s3a = s2a.clone(); 
s4a = Some(rt.intern("Expected whitespace to end one argument, but found trailing data"));
rt.enter(crate::m4_library_brigadier::c0::m0, &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.enter(crate::m4_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_EXPECTED_ARGUMENT_SEPARATOR", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m4_library_brigadier::c7::m28, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(crate::m4_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/mojang/brigadier/exceptions/BuiltInExceptions", "DISPATCHER_PARSE_EXCEPTION", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/brigadier/exceptions/BuiltInExceptions",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/brigadier/exceptions/BuiltInExceptionProvider"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "floatTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "integerTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "longTooLow", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "longTooHigh", descriptor: "()Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "literalIncorrect", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedStartOfQuote", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedEndOfQuote", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidEscape", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidBool", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidInt", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedInt", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidLong", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedLong", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidDouble", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedDouble", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerInvalidFloat", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedFloat", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedBool", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readerExpectedSymbol", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherUnknownCommand", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherUnknownArgument", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherExpectedArgumentSeparator", descriptor: "()Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: false, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "dispatcherParseException", descriptor: "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: false, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$16", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$15", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$14", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$13", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$12", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m32 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$11", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m33 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$10", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m34 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$9", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m35 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$8", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m36 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$7", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$6", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$5", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m42 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m43 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m44 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m45 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DOUBLE_TOO_SMALL", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DOUBLE_TOO_BIG", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FLOAT_TOO_SMALL", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FLOAT_TOO_BIG", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "INTEGER_TOO_SMALL", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "INTEGER_TOO_BIG", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LONG_TOO_SMALL", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LONG_TOO_BIG", descriptor: "Lcom/mojang/brigadier/exceptions/Dynamic2CommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LITERAL_INCORRECT", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_START_OF_QUOTE", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_END_OF_QUOTE", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_ESCAPE", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_BOOL", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_INT", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_INT", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_LONG", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_LONG", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_DOUBLE", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_DOUBLE", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_INVALID_FLOAT", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_FLOAT", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_BOOL", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "READER_EXPECTED_SYMBOL", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DISPATCHER_UNKNOWN_COMMAND", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DISPATCHER_UNKNOWN_ARGUMENT", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DISPATCHER_EXPECTED_ARGUMENT_SEPARATOR", descriptor: "Lcom/mojang/brigadier/exceptions/SimpleCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DISPATCHER_PARSE_EXCEPTION", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
