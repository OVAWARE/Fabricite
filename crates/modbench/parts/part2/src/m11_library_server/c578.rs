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
s2a = l2a.clone();
s3a = rt.make_lambda("java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", Target::Mod { code: crate::m11_library_server::c578::m4, descriptor: "(Ljava/lang/Enum;)I", is_static: true }, vec![]);
rt.enter(crate::m11_library_server::c579::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("net/minecraft/util/StringRepresentable$EnumCodec", "resolver", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Enum", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/StringRepresentable$EnumCodec",
    super_name: "net/minecraft/util/StringRepresentable$StringRepresentableCodec",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Enum;Ljava/util/function/Function;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("([TE;Ljava/util/function/Function<Ljava/lang/String;TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "byName", descriptor: "(Ljava/lang/String;)Ljava/lang/Enum;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "byName", descriptor: "(Ljava/lang/String;Ljava/lang/Enum;)Ljava/lang/Enum;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TE;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "byName", descriptor: "(Ljava/lang/String;Ljava/util/function/Supplier;)Ljava/lang/Enum;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;Ljava/util/function/Supplier<+TE;>;)TE;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(Ljava/lang/Enum;)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "resolver", descriptor: "Ljava/util/function/Function;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/function/Function<Ljava/lang/String;TE;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<E:Ljava/lang/Enum<TE;>;:Lnet/minecraft/util/StringRepresentable;>Lnet/minecraft/util/StringRepresentable$StringRepresentableCodec<TE;>;"), annotations: &[] },
    record: &[],
};
