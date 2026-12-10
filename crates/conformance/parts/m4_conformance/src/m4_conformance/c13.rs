#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/io/InputStream", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 5i32;
rt.put_field("conf/Conformance$Countdown", "left", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("conf/Conformance$Countdown", "left", "I", &s1a)?.i();
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
rt.put_field("conf/Conformance$Countdown", "left", &s1a, Value::I(s2i))?;
if s0i <= 0 { pc = 24; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 97i32;
s1a = l0a.clone();
s1i = rt.get_field("conf/Conformance$Countdown", "left", "I", &s1a)?.i();
s0i = s0i.wrapping_add(s1i);
pc = 25; continue 'run;
}
24 => {
s0i = -1i32;
pc = 25; continue 'run;
}
25 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/Conformance$Countdown",
    super_name: "java/io/InputStream",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "left", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
