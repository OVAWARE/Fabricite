#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2IntFunctions$EmptyFunction")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c9928::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/objects/Object2IntFunctions", "EMPTY_FUNCTION", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2IntFunctions",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;I)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;I)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;Ljava/lang/Integer;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;Ljava/lang/Integer;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntFunction;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntFunction<+TK;>;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "primitive", descriptor: "(Ljava/util/function/Function;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/function/Function<-TK;+Ljava/lang/Integer;>;)Lit/unimi/dsi/fastutil/objects/Object2IntFunction<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$primitive$0", descriptor: "(Ljava/util/function/Function;Ljava/lang/Object;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_FUNCTION", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntFunctions$EmptyFunction;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
