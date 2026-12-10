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

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = match rt.new_object("com/google/gson/internal/bind/JsonTreeWriter") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
match rt.enter(crate::m1_library_gson::c132::m0, &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s2a = l1a.clone();
match rt.invoke(Call::Virtual, "com/google/gson/TypeAdapter", "write", "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/gson/internal/bind/JsonTreeWriter", "get", "()Lcom/google/gson/JsonElement;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
l2a = s0a.take();
s0a = rt.new_object("com/google/gson/JsonIOException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m1_library_gson::c20::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 19; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/TypeAdapter$NullSafeTypeAdapter"));
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("com/google/gson/TypeAdapter$NullSafeTypeAdapter")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = None;
rt.enter(crate::m1_library_gson::c47::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/TypeAdapter",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "write", descriptor: "(Lcom/google/gson/stream/JsonWriter;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/gson/stream/JsonWriter;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/io/Writer;Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/io/Writer;TT;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "toJson", descriptor: "(Ljava/lang/Object;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(TT;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "toJsonTree", descriptor: "(Ljava/lang/Object;)Lcom/google/gson/JsonElement;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(TT;)Lcom/google/gson/JsonElement;"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/google/gson/stream/JsonReader;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/gson/stream/JsonReader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/io/Reader;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/io/Reader;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJson", descriptor: "(Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJsonTree", descriptor: "(Lcom/google/gson/JsonElement;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Lcom/google/gson/JsonElement;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "nullSafe", descriptor: "()Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("()Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
