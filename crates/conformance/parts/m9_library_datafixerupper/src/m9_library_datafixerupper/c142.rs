#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("com/mojang/datafixers/util/Function8", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/datafixers/util/Function16", name: "lambda$curry8$15", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function8;" }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s5a = l5a.clone();
s6a = l6a.clone();
s7a = l7a.clone();
s8a = l8a.clone();
s0a = rt.make_lambda("com/mojang/datafixers/util/Function8", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Interface, owner: "com/mojang/datafixers/util/Function16", name: "lambda$curry8$14", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;" }, vec![Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m31(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = l4a.clone();
s5a = l5a.clone();
s6a = l6a.clone();
s7a = l7a.clone();
s8a = l8a.clone();
s9a = l9a.clone();
s10a = l10a.clone();
s11a = l11a.clone();
s12a = l12a.clone();
s13a = l13a.clone();
s14a = l14a.clone();
s15a = l15a.clone();
s16a = l16a.clone();
s0a = rt.invoke(Call::Interface, "com/mojang/datafixers/util/Function16", "apply", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone()), Value::R(s7a.clone()), Value::R(s8a.clone()), Value::R(s9a.clone()), Value::R(s10a.clone()), Value::R(s11a.clone()), Value::R(s12a.clone()), Value::R(s13a.clone()), Value::R(s14a.clone()), Value::R(s15a.clone()), Value::R(s16a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/util/Function16",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "apply", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;)TR;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry", descriptor: "()Ljava/util/function/Function;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/function/Function<TT1;Lcom/mojang/datafixers/util/Function15<TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry2", descriptor: "()Ljava/util/function/BiFunction;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/function/BiFunction<TT1;TT2;Lcom/mojang/datafixers/util/Function14<TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry3", descriptor: "()Lcom/mojang/datafixers/util/Function3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function3<TT1;TT2;TT3;Lcom/mojang/datafixers/util/Function13<TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry4", descriptor: "()Lcom/mojang/datafixers/util/Function4;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function4<TT1;TT2;TT3;TT4;Lcom/mojang/datafixers/util/Function12<TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry5", descriptor: "()Lcom/mojang/datafixers/util/Function5;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function5<TT1;TT2;TT3;TT4;TT5;Lcom/mojang/datafixers/util/Function11<TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry6", descriptor: "()Lcom/mojang/datafixers/util/Function6;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function6<TT1;TT2;TT3;TT4;TT5;TT6;Lcom/mojang/datafixers/util/Function10<TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry7", descriptor: "()Lcom/mojang/datafixers/util/Function7;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function7<TT1;TT2;TT3;TT4;TT5;TT6;TT7;Lcom/mojang/datafixers/util/Function9<TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry8", descriptor: "()Lcom/mojang/datafixers/util/Function8;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function8<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;Lcom/mojang/datafixers/util/Function8<TT9;TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry9", descriptor: "()Lcom/mojang/datafixers/util/Function9;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function9<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;Lcom/mojang/datafixers/util/Function7<TT10;TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry10", descriptor: "()Lcom/mojang/datafixers/util/Function10;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function10<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;Lcom/mojang/datafixers/util/Function6<TT11;TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry11", descriptor: "()Lcom/mojang/datafixers/util/Function11;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function11<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;Lcom/mojang/datafixers/util/Function5<TT12;TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry12", descriptor: "()Lcom/mojang/datafixers/util/Function12;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function12<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;Lcom/mojang/datafixers/util/Function4<TT13;TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry13", descriptor: "()Lcom/mojang/datafixers/util/Function13;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function13<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;Lcom/mojang/datafixers/util/Function3<TT14;TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry14", descriptor: "()Lcom/mojang/datafixers/util/Function14;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function14<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;Ljava/util/function/BiFunction<TT15;TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "curry15", descriptor: "()Lcom/mojang/datafixers/util/Function15;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Function15<TT1;TT2;TT3;TT4;TT5;TT6;TT7;TT8;TT9;TT10;TT11;TT12;TT13;TT14;TT15;Ljava/util/function/Function<TT16;TR;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry15$29", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/function/Function;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry15$28", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry14$27", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/function/BiFunction;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry14$26", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry13$25", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function3;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry13$24", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry12$23", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function4;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry12$22", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry11$21", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function5;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry11$20", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry10$19", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function6;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry10$18", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry9$17", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function7;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry9$16", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry8$15", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function8;", is_static: false, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry8$14", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m31 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry7$13", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function9;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry7$12", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry6$11", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function10;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry6$10", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry5$9", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function11;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry5$8", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry4$7", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function12;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry4$6", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry3$5", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function13;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry3$4", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry2$3", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function14;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry2$2", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry$1", descriptor: "(Ljava/lang/Object;)Lcom/mojang/datafixers/util/Function15;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$curry$0", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<T1:Ljava/lang/Object;T2:Ljava/lang/Object;T3:Ljava/lang/Object;T4:Ljava/lang/Object;T5:Ljava/lang/Object;T6:Ljava/lang/Object;T7:Ljava/lang/Object;T8:Ljava/lang/Object;T9:Ljava/lang/Object;T10:Ljava/lang/Object;T11:Ljava/lang/Object;T12:Ljava/lang/Object;T13:Ljava/lang/Object;T14:Ljava/lang/Object;T15:Ljava/lang/Object;T16:Ljava/lang/Object;R:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
