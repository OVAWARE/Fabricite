#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/util/Either$Left")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c141::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/util/Either$Right")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m9_library_datafixerupper::c159::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s2a = rt.invoke(Call::Static, "java/util/function/Function", "identity", "()Ljava/util/function/Function;", &[])?.r();
s0a = rt.invoke(Call::Virtual, "com/mojang/datafixers/util/Either", "map", "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/util/Either",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/App"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "unbox", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<L:Ljava/lang/Object;R:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/datafixers/util/Either$Mu<TR;>;TL;>;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapBoth", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<C:Ljava/lang/Object;D:Ljava/lang/Object;>(Ljava/util/function/Function<-TL;+TC;>;Ljava/util/function/Function<-TR;+TD;>;)Lcom/mojang/datafixers/util/Either<TC;TD;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TL;+TT;>;Ljava/util/function/Function<-TR;+TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifLeft", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/util/function/Consumer<-TL;>;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "ifRight", descriptor: "(Ljava/util/function/Consumer;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/util/function/Consumer<-TR;>;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "left", descriptor: "()Ljava/util/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Optional<TL;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "right", descriptor: "()Ljava/util/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Optional<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapLeft", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TL;+TT;>;)Lcom/mojang/datafixers/util/Either<TT;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapRight", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Function<-TR;+TT;>;)Lcom/mojang/datafixers/util/Either<TL;TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "left", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<L:Ljava/lang/Object;R:Ljava/lang/Object;>(TL;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "right", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<L:Ljava/lang/Object;R:Ljava/lang/Object;>(TR;)Lcom/mojang/datafixers/util/Either<TL;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "orThrow", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()TL;"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "()Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Either<TR;TL;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "flatMap", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Either;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<L2:Ljava/lang/Object;>(Ljava/util/function/Function<TL;Lcom/mojang/datafixers/util/Either<TL2;TR;>;>;)Lcom/mojang/datafixers/util/Either<TL2;TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lcom/mojang/datafixers/util/Either;)Ljava/lang/Object;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<U:Ljava/lang/Object;>(Lcom/mojang/datafixers/util/Either<+TU;+TU;>;)TU;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$orThrow$3", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$orThrow$2", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mapRight$1", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$mapLeft$0", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Either;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<L:Ljava/lang/Object;R:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/datafixers/util/Either$Mu<TR;>;TL;>;"), annotations: &[] },
    record: &[],
};
