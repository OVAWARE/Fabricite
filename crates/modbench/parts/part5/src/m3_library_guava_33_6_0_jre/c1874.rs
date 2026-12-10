#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/lang/Object")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("com/google/common/util/concurrent/LazyLogger", "lock", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/util/concurrent/LazyLogger", "loggerName", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/LazyLogger", "logger", "Ljava/util/logging/Logger;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/util/concurrent/LazyLogger", "lock", "Ljava/lang/Object;", &s0a)?.r();
s1a = s0a.clone(); 
l2a = s1a.take();
s0a = l0a.clone();
s0a = match rt.get_field("com/google/common/util/concurrent/LazyLogger", "logger", "Ljava/util/logging/Logger;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = l1a.clone();
if s0a.is_none() { pc = 31; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l1a.clone();
s1a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = match rt.get_field("com/google/common/util/concurrent/LazyLogger", "loggerName", "Ljava/lang/String;", &s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.invoke(Call::Static, "java/util/logging/Logger", "getLogger", "(Ljava/lang/String;)Ljava/util/logging/Logger;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s2a = s1a.clone(); s1a = s0a.clone(); s0a = s2a.clone(); 
match rt.put_field("com/google/common/util/concurrent/LazyLogger", "logger", &s1a, Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
46 => {
l3a = s0a.take();
s0a = l2a.clone();
s0a = l3a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 46; continue 'run; }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 46; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/util/concurrent/LazyLogger",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Class;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<*>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Ljava/util/logging/Logger;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "lock", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "loggerName", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "logger", descriptor: "Ljava/util/logging/Logger;", is_static: false, constant: None, meta: Meta { access: 0x42, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
