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

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m5_library_gson::c85::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l0a = s0a.take();
s0i = rt.init("com/google/gson/internal/JavaVersion").and_then(|()| rt.enter(crate::m5_library_gson::c66::m5, &[]))?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = Some(Obj::class("java/lang/reflect/AccessibleObject"));
s1a = Some(rt.intern("canAccess"));
s2i = 1i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s3a = s2a.clone(); 
s4i = 0i32;
s5a = Some(Obj::class("java/lang/Object"));
match rt.array_store(&s3a, s4i, Value::R(s5a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l1a = s0a.take();
s0a = match rt.new_object("com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker$1") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l1a.clone();
match rt.enter(crate::m5_library_gson::c83::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l0a = s0a.take();
pc = 38; continue 'run;
}
37 => {
l1a = s0a.take();
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 50; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.new_object("com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker$2")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_gson::c84::m0, &[Value::R(s1a.clone())])?;
l0a = s0a.take();
pc = 50; continue 'run;
}
50 => {
s0a = l0a.clone();
rt.put_static("com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker", "INSTANCE", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchMethodException") { s0a = Some(thrown.0); pc = 37; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canAccess", descriptor: "(Ljava/lang/reflect/AccessibleObject;Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/ReflectionAccessFilterHelper$1;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "INSTANCE", descriptor: "Lcom/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: None, annotations: &[] },
    record: &[],
};
