#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/brigadier/StringReader")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(::calcite_conformance_m8_library_brigadier::m8_library_brigadier::c20::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s1i = l1i;
rt.invoke(Call::Virtual, "com/mojang/brigadier/StringReader", "setCursor", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/parsing/packrat/commands/StringReaderTerms",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "word", descriptor: "(Ljava/lang/String;)Lnet/minecraft/util/parsing/packrat/Term;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/String;)Lnet/minecraft/util/parsing/packrat/Term<Lcom/mojang/brigadier/StringReader;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "character", descriptor: "(C)Lnet/minecraft/util/parsing/packrat/Term;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(C)Lnet/minecraft/util/parsing/packrat/Term<Lcom/mojang/brigadier/StringReader;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "characters", descriptor: "(CC)Lnet/minecraft/util/parsing/packrat/Term;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(CC)Lnet/minecraft/util/parsing/packrat/Term<Lcom/mojang/brigadier/StringReader;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createReader", descriptor: "(Ljava/lang/String;I)Lcom/mojang/brigadier/StringReader;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
