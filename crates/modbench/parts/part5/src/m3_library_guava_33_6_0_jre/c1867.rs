#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0j = match rt.invoke(Call::Virtual, "java/time/Duration", "toNanos", "()J", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
return Ok(Value::J(s0j));
}
5 => {
l1a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/time/Duration", "isNegative", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0j = i64::MIN;
pc = 22; continue 'run;
}
19 => {
s0j = 9223372036854775807i64;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::J(s0j));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ArithmeticException") { s0a = Some(thrown.0); pc = 5; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/Internal",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "toNanosSaturated", descriptor: "(Ljava/time/Duration;)J", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/J2ktIncompatible;", "Lcom/google/common/annotations/GwtIncompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
