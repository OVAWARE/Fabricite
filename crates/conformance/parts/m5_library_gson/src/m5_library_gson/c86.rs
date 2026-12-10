#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 49; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/google/gson/ReflectionAccessFilter")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "com/google/gson/ReflectionAccessFilter", "check", "(Ljava/lang/Class;)Lcom/google/gson/ReflectionAccessFilter$FilterResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "INDECISIVE", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 46; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
46 => {
pc = 7; continue 'run;
}
49 => {
s0a = rt.get_static("com/google/gson/ReflectionAccessFilter$FilterResult", "ALLOW", "Lcom/google/gson/ReflectionAccessFilter$FilterResult;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker", "INSTANCE", "Lcom/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker;")?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/google/gson/internal/ReflectionAccessFilterHelper$AccessChecker", "canAccess", "(Ljava/lang/reflect/AccessibleObject;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/ReflectionAccessFilterHelper",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isJavaType", descriptor: "(Ljava/lang/Class;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isJavaType", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAndroidType", descriptor: "(Ljava/lang/Class;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "isAndroidType", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isAnyPlatformType", descriptor: "(Ljava/lang/Class;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/lang/Class<*>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "getFilterResult", descriptor: "(Ljava/util/List;Ljava/lang/Class;)Lcom/google/gson/ReflectionAccessFilter$FilterResult;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/List<Lcom/google/gson/ReflectionAccessFilter;>;Ljava/lang/Class<*>;)Lcom/google/gson/ReflectionAccessFilter$FilterResult;"), annotations: &[] }, default: None },
        MethodInfo { name: "canAccess", descriptor: "(Ljava/lang/reflect/AccessibleObject;Ljava/lang/Object;)Z", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
