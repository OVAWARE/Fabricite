#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("java.version"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = l0a.clone();
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m5_library_gson::c66::m1, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m5_library_gson::c66::m2, &[Value::R(s0a.clone())]))?.i();
l1i = s0i;
s0i = l1i;
s1i = -1i32;
if s0i != s1i { pc = 15; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m5_library_gson::c66::m3, &[Value::R(s0a.clone())]))?.i();
l1i = s0i;
pc = 15; continue 'run;
}
15 => {
s0i = l1i;
s1i = -1i32;
if s0i != s1i { pc = 23; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = 6i32;
return Ok(Value::I(s0i));
}
23 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = Some(rt.intern("[._]"));
s2i = 3i32;
s0a = match rt.invoke(Call::Virtual, "java/lang/String", "split", "(Ljava/lang/String;I)[Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = l1a.clone();
s1i = 0i32;
s0a = match rt.array_load(&s0a, s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l2i = s0i;
s0i = l2i;
s1i = 1i32;
if s0i != s1i { pc = 33; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1i = 1i32;
if s0i <= s1i { pc = 33; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l1a.clone();
s1i = 1i32;
s0a = match rt.array_load(&s0a, s1i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
33 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
35 => {
l1a = s0a.take();
s0i = -1i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 35; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("java/lang/StringBuilder") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l1a = s0a.take();
s0i = 0i32;
l2i = s0i;
pc = 10; continue 'run;
}
10 => {
s0i = l2i;
s1a = l0a.clone();
s1i = match rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i >= s1i { pc = 43; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1i = l2i;
s0i = match rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l3i = s0i;
s0i = l3i;
s0i = match rt.invoke(Call::Static, "java/lang/Character", "isDigit", "(C)Z", &[Value::I(s0i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
if s0i == 0 { pc = 43; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l1a.clone();
s1i = l3i;
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2i = l2i.wrapping_add(1i32);
pc = 10; continue 'run;
}
43 => {
s0a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
51 => {
l1a = s0a.take();
s0i = -1i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 51; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("com/google/gson/internal/JavaVersion", "majorJavaVersion", "I")?.i();
s1i = 9i32;
if s0i < s1i { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m5_library_gson::c66::m0, &[]))?.i();
rt.put_static("com/google/gson/internal/JavaVersion", "majorJavaVersion", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/JavaVersion",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "determineMajorJavaVersion", descriptor: "()I", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseMajorJavaVersion", descriptor: "(Ljava/lang/String;)I", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseDotted", descriptor: "(Ljava/lang/String;)I", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "extractBeginningInt", descriptor: "(Ljava/lang/String;)I", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMajorJavaVersion", descriptor: "()I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isJava9OrLater", descriptor: "()Z", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "majorJavaVersion", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
