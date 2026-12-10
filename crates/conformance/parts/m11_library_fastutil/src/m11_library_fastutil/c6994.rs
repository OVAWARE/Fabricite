#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/Int2ObjectFunctions$EmptyFunction")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c6989::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/ints/Int2ObjectFunctions", "EMPTY_FUNCTION", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/Int2ObjectFunctions",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(ILjava/lang/Object;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(ITV;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Integer;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/lang/Integer;TV;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<+TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "primitive", descriptor: "(Ljava/util/function/Function;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<V:Ljava/lang/Object;>(Ljava/util/function/Function<-Ljava/lang/Integer;+TV;>;)Lit/unimi/dsi/fastutil/ints/Int2ObjectFunction<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_FUNCTION", descriptor: "Lit/unimi/dsi/fastutil/ints/Int2ObjectFunctions$EmptyFunction;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
