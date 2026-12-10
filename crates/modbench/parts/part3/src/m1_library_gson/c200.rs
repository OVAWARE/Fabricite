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
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
rt.enter(crate::m1_library_gson::c198::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Class"));
s2a = Some(rt.intern("isRecord"));
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/Class", s3i)?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "isRecord", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = Some(Obj::class("java/lang/Class"));
s2a = Some(rt.intern("getRecordComponents"));
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/Class", s3i)?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getRecordComponents", &s0a, Value::R(s1a.clone()))?;
s0a = Some(rt.intern("java.lang.reflect.RecordComponent"));
s0a = rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("getName"));
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/Class", s3i)?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getName", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = Some(rt.intern("getType"));
s3i = 0i32;
s3a = rt.new_ref_array("java/lang/Class", s3i)?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getType", &s0a, Value::R(s1a.clone()))?;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "isRecord", "Ljava/lang/reflect/Method;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s2i = 0i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/Boolean") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0i = match rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
return Ok(Value::I(s0i));
}
19 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m16, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 19; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getRecordComponents", "Ljava/lang/reflect/Method;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s2i = 0i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "[Ljava/lang/Object;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l2a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_ref_array("java/lang/String", s0i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 25; continue 'run;
}
25 => {
s0i = l4i;
s1a = l2a.clone();
s1i = match rt.array_length(&s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
if s0i >= s1i { pc = 60; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
s1i = l4i;
s2a = l0a.clone();
s2a = match rt.get_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getName", "Ljava/lang/reflect/Method;", &s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l2a.clone();
s4i = l4i;
s3a = match rt.array_load(&s3a, s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4i = 0i32;
s4a = match rt.new_ref_array("java/lang/Object", s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.check_cast(s2a.take(), "java/lang/String") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.array_store(&s0a, s1i, Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4i = l4i.wrapping_add(1i32);
pc = 25; continue 'run;
}
60 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
62 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m16, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 62; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = match rt.get_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getRecordComponents", "Ljava/lang/reflect/Method;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s2i = 0i32;
s2a = match rt.new_ref_array("java/lang/Object", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "[Ljava/lang/Object;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l2a = s0a.take();
s0a = l2a.clone();
s0i = match rt.array_length(&s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.new_ref_array("java/lang/Class", s0i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
pc = 25; continue 'run;
}
25 => {
s0i = l4i;
s1a = l2a.clone();
s1i = match rt.array_length(&s1a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
if s0i >= s1i { pc = 60; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l3a.clone();
s1i = l4i;
s2a = l0a.clone();
s2a = match rt.get_field("com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper", "getType", "Ljava/lang/reflect/Method;", &s2a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l2a.clone();
s4i = l4i;
s3a = match rt.array_load(&s3a, s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s4i = 0i32;
s4a = match rt.new_ref_array("java/lang/Object", s4i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s2a = match rt.invoke(Call::Virtual, "java/lang/reflect/Method", "invoke", "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2a = match rt.check_cast(s2a.take(), "java/lang/Class") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
match rt.array_store(&s0a, s1i, Value::R(s2a.clone())) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
l4i = l4i.wrapping_add(1i32);
pc = 25; continue 'run;
}
60 => {
s0a = l1a.clone();
s1a = l3a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getDeclaredConstructor", "([Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
66 => {
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m16, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 66; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l2a.clone();
s1a = match rt.invoke(Call::Virtual, "java/lang/reflect/Field", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s2i = 0i32;
s2a = match rt.new_ref_array("java/lang/Class", s2i) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s0a = match rt.invoke(Call::Virtual, "java/lang/Class", "getMethod", "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.init("com/google/gson/internal/reflect/ReflectionHelper").and_then(|()| rt.enter(crate::m1_library_gson::c201::m16, &[Value::R(s0a.clone())]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ReflectiveOperationException") { s0a = Some(thrown.0); pc = 13; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m1_library_gson::c200::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/reflect/ReflectionHelper$RecordSupportedHelper",
    super_name: "com/google/gson/internal/reflect/ReflectionHelper$RecordHelper",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isRecord", descriptor: "(Ljava/lang/Class;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getRecordComponentNames", descriptor: "(Ljava/lang/Class;)[Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<*>;)[Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "getCanonicalRecordConstructor", descriptor: "(Ljava/lang/Class;)Ljava/lang/reflect/Constructor;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;)Ljava/lang/reflect/Constructor<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getAccessor", descriptor: "(Ljava/lang/Class;Ljava/lang/reflect/Field;)Ljava/lang/reflect/Method;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Class<*>;Ljava/lang/reflect/Field;)Ljava/lang/reflect/Method;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/reflect/ReflectionHelper$1;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "isRecord", descriptor: "Ljava/lang/reflect/Method;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "getRecordComponents", descriptor: "Ljava/lang/reflect/Method;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "getName", descriptor: "Ljava/lang/reflect/Method;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "getType", descriptor: "Ljava/lang/reflect/Method;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
