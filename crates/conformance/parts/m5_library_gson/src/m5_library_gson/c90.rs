#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
l1i = s0i;
s0a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/stream/JsonReader", "peek", "()Lcom/google/gson/stream/JsonToken;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l2a = s0a.take();
s0i = 0i32;
l1i = s0i;
s0a = match rt.get_static("com/google/gson/internal/bind/JsonElementTypeAdapter", "ADAPTER", "Lcom/google/gson/internal/bind/JsonElementTypeAdapter;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l0a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "read", "(Lcom/google/gson/stream/JsonReader;)Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
17 => {
l2a = s0a.take();
s0i = l1i;
if s0i == 0 { pc = 26; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.get_static("com/google/gson/JsonNull", "INSTANCE", "Lcom/google/gson/JsonNull;")?.r();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
35 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
45 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
55 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonSyntaxException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m5_library_gson::c29::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/EOFException") { s0a = Some(thrown.0); pc = 17; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "com/google/gson/stream/MalformedJsonException") { s0a = Some(thrown.0); pc = 35; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 45; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 55; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/bind/JsonElementTypeAdapter", "ADAPTER", "Lcom/google/gson/internal/bind/JsonElementTypeAdapter;")?.r();
s1a = l1a.clone();
s2a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonElementTypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/io/Writer"));
if s0i == 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/io/Writer")?;
pc = 22; continue 'run;
}
14 => {
s0a = rt.new_object("com/google/gson/internal/Streams$AppendableWriter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m5_library_gson::c89::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
pc = 22; continue 'run;
}
22 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/Streams",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Lcom/google/gson/stream/JsonReader;)Lcom/google/gson/JsonElement;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/stream/JsonWriter;)V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writerForAppendable", descriptor: "(Ljava/lang/Appendable;)Ljava/io/Writer;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
