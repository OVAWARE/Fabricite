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
rt.enter(crate::m5_library_gson::c67::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/internal/bind/JsonTreeReader"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/gson/internal/bind/JsonTreeReader")?;
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeReader", "promoteNameToValue", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
15 => {
s0a = l1a.clone();
s0i = rt.get_field("com/google/gson/stream/JsonReader", "peeked", "I", &s0a)?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 29; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "doPeek", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
pc = 29; continue 'run;
}
29 => {
s0i = l2i;
s1i = 13i32;
if s0i != s1i { pc = 44; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
s1i = 9i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 81; continue 'run;
}
44 => {
s0i = l2i;
s1i = 12i32;
if s0i != s1i { pc = 59; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l1a.clone();
s1i = 8i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 81; continue 'run;
}
59 => {
s0i = l2i;
s1i = 14i32;
if s0i != s1i { pc = 74; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0a = l1a.clone();
s1i = 10i32;
rt.put_field("com/google/gson/stream/JsonReader", "peeked", &s0a, Value::I(s1i))?;
pc = 81; continue 'run;
}
74 => {
s0a = l1a.clone();
s1a = Some(rt.intern("a name"));
s0a = rt.init("com/google/gson/stream/JsonReader").and_then(|()| rt.enter(crate::m5_library_gson::c215::m46, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
81 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/stream/JsonReader$1",
    super_name: "com/google/gson/internal/JsonReaderInternalAccess",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "promoteNameToValue", descriptor: "(Lcom/google/gson/stream/JsonReader;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
