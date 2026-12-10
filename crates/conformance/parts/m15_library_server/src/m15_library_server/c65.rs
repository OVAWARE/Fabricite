#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
pc = match s0i { 8i32 => 40, 9i32 => 45, 10i32 => 50, 11i32 => 65, 12i32 => 55, 13i32 => 60, _ => 65 }; continue 'run;
}
40 => {
s0a = Some(rt.intern("b"));
pc = 88; continue 'run;
}
45 => {
s0a = Some(rt.intern("t"));
pc = 88; continue 'run;
}
50 => {
s0a = Some(rt.intern("n"));
pc = 88; continue 'run;
}
55 => {
s0a = Some(rt.intern("f"));
pc = 88; continue 'run;
}
60 => {
s0a = Some(rt.intern("r"));
pc = 88; continue 'run;
}
65 => {
s0i = l0i;
s1i = 32i32;
if s0i >= s1i { pc = 87; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "HEX_ESCAPE", "Ljava/util/HexFormat;")?.r();
s1i = l0i;
s1i = (s1i as i8) as i32;
s0a = rt.invoke(Call::Virtual, "java/util/HexFormat", "toHexDigits", "(B)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.concat("x\u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
pc = 88; continue 'run;
}
87 => {
s0a = None;
pc = 88; continue 'run;
}
88 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("snbt.parser.no_such_operation"));
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatableEscape", "(Ljava/lang/String;[Ljava/lang/Object;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m38(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("snbt.parser.invalid_codepoint"));
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatableEscape", "(Ljava/lang/String;[Ljava/lang/Object;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m39(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("snbt.parser.expected_hex_escape"));
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatableEscape", "(Ljava/lang/String;[Ljava/lang/Object;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m40(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("snbt.parser.number_parse_failure"));
s1i = 1i32;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
s2a = s1a.clone(); 
s3i = 0i32;
s4a = l0a.clone();
rt.array_store(&s2a, s3i, Value::R(s4a.clone()))?;
s0a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatableEscape", "(Ljava/lang/String;[Ljava/lang/Object;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m41(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c65::m40, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_NUMBER_PARSE_FAILURE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c65::m39, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_HEX_ESCAPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c65::m38, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_CODEPOINT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/DynamicCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m15_library_server::c65::m37, descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true }, vec![]);
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c17::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_NO_SUCH_OPERATION", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_integer_type"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_INTEGER_TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_float_type"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_FLOAT_TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_non_negative_number"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_NON_NEGATIVE_NUMBER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.invalid_character_name"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_CHARACTER_NAME", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.invalid_array_element_type"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_ARRAY_ELEMENT_TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.invalid_unquoted_start"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_UNQUOTED_START", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_unquoted_string"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_UNQUOTED_STRING", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.invalid_string_contents"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_STRING_CONTENTS", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_binary_numeral"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_BINARY_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.underscore_not_allowed"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_UNDESCORE_NOT_ALLOWED", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_decimal_numeral"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_DECIMAL_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.expected_hex_numeral"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_HEX_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.empty_key"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EMPTY_KEY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.leading_zero_not_allowed"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_LEADING_ZERO_NOT_ALLOWED", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/mojang/brigadier/exceptions/SimpleCommandExceptionType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("snbt.parser.infinity_not_allowed"));
s2a = rt.invoke(Call::Static, "net/minecraft/network/chat/Component", "translatable", "(Ljava/lang/String;)Lnet/minecraft/network/chat/MutableComponent;", &[Value::R(s2a.clone())])?.r();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m15_library_server::c114::m1, &[Value::R(s0a.clone())]))?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INFINITY_NOT_ALLOWED", Value::R(s0a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/HexFormat", "of", "()Ljava/util/HexFormat;", &[])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HexFormat", "withUpperCase", "()Ljava/util/HexFormat;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "HEX_ESCAPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/SnbtGrammar$1")?;
s1a = s0a.clone(); 
s2a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_BINARY_NUMERAL", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
s3a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_UNDESCORE_NOT_ALLOWED", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
rt.enter(crate::m15_library_server::c48::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "BINARY_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/SnbtGrammar$2")?;
s1a = s0a.clone(); 
s2a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_DECIMAL_NUMERAL", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
s3a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_UNDESCORE_NOT_ALLOWED", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
rt.enter(crate::m15_library_server::c49::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "DECIMAL_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/SnbtGrammar$3")?;
s1a = s0a.clone(); 
s2a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_EXPECTED_HEX_NUMERAL", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
s3a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_UNDESCORE_NOT_ALLOWED", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
rt.enter(crate::m15_library_server::c50::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "HEX_NUMERAL", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/SnbtGrammar$4")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/nbt/SnbtGrammar", "ERROR_INVALID_STRING_CONTENTS", "Lnet/minecraft/util/parsing/packrat/DelayedException;")?.r();
rt.enter(crate::m15_library_server::c51::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "PLAIN_STRING_CHUNK", Value::R(s0a.clone()))?;
s0a = rt.new_object("net/minecraft/nbt/SnbtGrammar$5")?;
s1a = s0a.clone(); 
s2a = rt.init("it/unimi/dsi/fastutil/chars/CharList").and_then(|()| rt.enter(::calcite_conformance_m11_library_fastutil::m11_library_fastutil::c3057::m35, &[]))?.r();
rt.enter(crate::m15_library_server::c52::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("net/minecraft/nbt/SnbtGrammar", "NUMBER_LOOKEAHEAD", Value::R(s0a.clone()))?;
s0a = Some(rt.intern("[-a-zA-Z0-9 ]+"));
s0a = rt.invoke(Call::Static, "java/util/regex/Pattern", "compile", "(Ljava/lang/String;)Ljava/util/regex/Pattern;", &[Value::R(s0a.clone())])?.r();
rt.put_static("net/minecraft/nbt/SnbtGrammar", "UNICODE_NAME", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/SnbtGrammar",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createNumberParseError", descriptor: "(Ljava/lang/NumberFormatException;)Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/NumberFormatException;)Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "escapeControlCharacters", descriptor: "(C)Ljava/lang/String;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAllowedToStartUnquotedString", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canStartNumber", descriptor: "(C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "needsUnderscoreRemoval", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cleanAndAppend", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/String;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "cleanAndAppend", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/String;Z)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseUnsignedShort", descriptor: "(Ljava/lang/String;I)S", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createFloat", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/nbt/SnbtGrammar$Sign;Ljava/lang/String;Ljava/lang/String;Lnet/minecraft/nbt/SnbtGrammar$Signed;Lnet/minecraft/nbt/SnbtGrammar$TypeSuffix;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lnet/minecraft/nbt/SnbtGrammar$Sign;Ljava/lang/String;Ljava/lang/String;Lnet/minecraft/nbt/SnbtGrammar$Signed<Ljava/lang/String;>;Lnet/minecraft/nbt/SnbtGrammar$TypeSuffix;Lnet/minecraft/util/parsing/packrat/ParseState<*>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "convertFloat", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/ParseState;Ljava/lang/String;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lnet/minecraft/util/parsing/packrat/ParseState<*>;Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "convertDouble", descriptor: "(Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/ParseState;Ljava/lang/String;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;Lnet/minecraft/util/parsing/packrat/ParseState<*>;Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "joinList", descriptor: "(Ljava/util/List;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/util/List<Ljava/lang/String;>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "createParser", descriptor: "(Lcom/mojang/serialization/DynamicOps;)Lnet/minecraft/util/parsing/packrat/commands/Grammar;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/mojang/serialization/DynamicOps<TT;>;)Lnet/minecraft/util/parsing/packrat/commands/Grammar<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$22", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$21", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/Atom;Ljava/lang/Object;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$20", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$19", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$ArrayPrefix;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$18", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$17", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Ljava/lang/Object;Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$16", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$15", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/util/Map$Entry;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$14", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$13", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lcom/mojang/serialization/DynamicOps;Ljava/lang/Object;Ljava/lang/Object;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$12", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$11", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$10", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$9", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$8", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$7", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$6", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$5", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lcom/mojang/serialization/DynamicOps;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$4", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$Signed;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$3", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$TypeSuffix;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$2", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$IntegerLiteral;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$1", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$IntegerSuffix;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createParser$0", descriptor: "(Lnet/minecraft/util/parsing/packrat/Atom;Lnet/minecraft/util/parsing/packrat/Scope;)Lnet/minecraft/nbt/SnbtGrammar$Sign;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m38 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m39 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/lang/Object;)Lcom/mojang/brigadier/Message;", is_static: true, code: Some(m40 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m41 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ERROR_NUMBER_PARSE_FAILURE", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_HEX_ESCAPE", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ERROR_INVALID_CODEPOINT", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ERROR_NO_SUCH_OPERATION", descriptor: "Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_INTEGER_TYPE", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_FLOAT_TYPE", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_NON_NEGATIVE_NUMBER", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INVALID_CHARACTER_NAME", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INVALID_ARRAY_ELEMENT_TYPE", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INVALID_UNQUOTED_START", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_UNQUOTED_STRING", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INVALID_STRING_CONTENTS", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_BINARY_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_UNDESCORE_NOT_ALLOWED", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_DECIMAL_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EXPECTED_HEX_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_EMPTY_KEY", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_LEADING_ZERO_NOT_ALLOWED", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "ERROR_INFINITY_NOT_ALLOWED", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "HEX_ESCAPE", descriptor: "Ljava/util/HexFormat;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "BINARY_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/commands/NumberRunParseRule;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DECIMAL_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/commands/NumberRunParseRule;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "HEX_NUMERAL", descriptor: "Lnet/minecraft/util/parsing/packrat/commands/NumberRunParseRule;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PLAIN_STRING_CHUNK", descriptor: "Lnet/minecraft/util/parsing/packrat/commands/GreedyPredicateParseRule;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_LOOKEAHEAD", descriptor: "Lnet/minecraft/util/parsing/packrat/commands/StringReaderTerms$TerminalCharacters;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "UNICODE_NAME", descriptor: "Ljava/util/regex/Pattern;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
