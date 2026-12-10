#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = 2147483647i32;
s3a = l2a.clone();
rt.enter(crate::m11_library_server::c1231::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("net/minecraft/util/parsing/packrat/commands/GreedyPredicateParseRule", "minSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("net/minecraft/util/parsing/packrat/commands/GreedyPredicateParseRule", "maxSize", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("net/minecraft/util/parsing/packrat/commands/GreedyPredicateParseRule", "error", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/parsing/packrat/commands/GreedyPredicateParseRule",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/util/parsing/packrat/Rule"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(ILnet/minecraft/util/parsing/packrat/DelayedException;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(IILnet/minecraft/util/parsing/packrat/DelayedException;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(IILnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/util/parsing/packrat/ParseState<Lcom/mojang/brigadier/StringReader;>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "isAccepted", descriptor: "(C)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "minSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "maxSize", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "error", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("Ljava/lang/Object;Lnet/minecraft/util/parsing/packrat/Rule<Lcom/mojang/brigadier/StringReader;Ljava/lang/String;>;"), annotations: &[] },
    record: &[],
};
