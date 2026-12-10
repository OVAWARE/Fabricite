#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("com/google/common/base/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/google/common/escape/Escaper", name: "escape", descriptor: "(Ljava/lang/String;)Ljava/lang/String;" }, vec![Value::R(s1a.clone())]);
rt.put_field("com/google/common/escape/Escaper", "asFunction", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/escape/Escaper",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escape", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFunction", descriptor: "()Lcom/google/common/base/Function;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/common/base/Function<Ljava/lang/String;Ljava/lang/String;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "asFunction", descriptor: "Lcom/google/common/base/Function;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Lcom/google/common/base/Function<Ljava/lang/String;Ljava/lang/String;>;"), annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;", "Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[("value", AnnotationValue::Str("Use Escapers.nullEscaper() or another methods from the *Escapers classes"))] }] },
    record: &[],
};
