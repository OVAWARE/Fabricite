#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
s1a = Some(Obj::class("java/sql/Timestamp"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/util/Date"));
s0a = rt.invoke(Call::Virtual, "com/google/gson/Gson", "getAdapter", "(Ljava/lang/Class;)Lcom/google/gson/TypeAdapter;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = rt.new_object("com/google/gson/internal/sql/SqlTimestampTypeAdapter")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s3a = None;
rt.enter(crate::m1_library_gson::c207::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/sql/SqlTimestampTypeAdapter$1",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
