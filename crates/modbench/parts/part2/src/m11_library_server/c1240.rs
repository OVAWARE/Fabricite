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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/CharList", "intStream", "()Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Character", name: "toString", descriptor: "(I)Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "mapToObj", "(Ljava/util/function/IntFunction;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("|"));
s1a = rt.invoke(Call::Static, "java/util/stream/Collectors", "joining", "(Ljava/lang/CharSequence;)Ljava/util/stream/Collector;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "collect", "(Ljava/util/stream/Collector;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = rt.get_static("com/mojang/brigadier/exceptions/CommandSyntaxException", "BUILT_IN_EXCEPTIONS", "Lcom/mojang/brigadier/exceptions/BuiltInExceptionProvider;")?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/brigadier/exceptions/BuiltInExceptionProvider", "literalIncorrect", "()Lcom/mojang/brigadier/exceptions/DynamicCommandExceptionType;", &[Value::R(s1a.clone())])?.r();
s2a = l2a.clone();
s1a = rt.init("net/minecraft/util/parsing/packrat/DelayedException").and_then(|()| rt.enter(crate::m11_library_server::c1196::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("net/minecraft/util/parsing/packrat/commands/StringReaderTerms$TerminalCharacters", "error", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.make_lambda("net/minecraft/util/parsing/packrat/SuggestionSupplier", "possibleValues", "(Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/util/stream/Stream;", Target::Mod { code: crate::m11_library_server::c1240::m3, descriptor: "(Lit/unimi/dsi/fastutil/chars/CharList;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/util/stream/Stream;", is_static: true }, vec![Value::R(s1a.clone())]);
rt.put_field("net/minecraft/util/parsing/packrat/commands/StringReaderTerms$TerminalCharacters", "suggestions", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/chars/CharList", "intStream", "()Ljava/util/stream/IntStream;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Character", name: "toString", descriptor: "(I)Ljava/lang/String;" }, vec![]);
s0a = rt.invoke(Call::Interface, "java/util/stream/IntStream", "mapToObj", "(Ljava/util/function/IntFunction;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/parsing/packrat/commands/StringReaderTerms$TerminalCharacters",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/util/parsing/packrat/Term"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharList;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lnet/minecraft/util/parsing/packrat/ParseState;Lnet/minecraft/util/parsing/packrat/Scope;Lnet/minecraft/util/parsing/packrat/Control;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lnet/minecraft/util/parsing/packrat/ParseState<Lcom/mojang/brigadier/StringReader;>;Lnet/minecraft/util/parsing/packrat/Scope;Lnet/minecraft/util/parsing/packrat/Control;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isAccepted", descriptor: "(C)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharList;Lnet/minecraft/util/parsing/packrat/ParseState;)Ljava/util/stream/Stream;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "error", descriptor: "Lnet/minecraft/util/parsing/packrat/DelayedException;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lnet/minecraft/util/parsing/packrat/DelayedException<Lcom/mojang/brigadier/exceptions/CommandSyntaxException;>;"), annotations: &[] } }, FieldInfo { name: "suggestions", descriptor: "Lnet/minecraft/util/parsing/packrat/SuggestionSupplier;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lnet/minecraft/util/parsing/packrat/SuggestionSupplier<Lcom/mojang/brigadier/StringReader;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("Ljava/lang/Object;Lnet/minecraft/util/parsing/packrat/Term<Lcom/mojang/brigadier/StringReader;>;"), annotations: &[] },
    record: &[],
};
