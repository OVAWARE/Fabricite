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

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/gson/reflect/TypeToken", "getRawType", "()Ljava/lang/Class;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = Some(rt.intern("java.time."));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 19; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = None;
l4a = s0a.take();
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/Duration"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 36; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m8, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
36 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/Instant"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 50; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m9, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
50 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/LocalDate"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 64; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m10, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
64 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/LocalTime"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 78; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = rt.get_static("com/google/gson/internal/bind/JavaTimeTypeAdapters", "LOCAL_TIME", "Lcom/google/gson/TypeAdapter;")?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
78 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/LocalDateTime"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 93; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m11, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
93 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/MonthDay"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 107; continue 'run; }
pc = 99; continue 'run;
}
99 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m12, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
107 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/OffsetDateTime"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 122; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m13, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
122 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/OffsetTime"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 137; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m14, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
137 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/Period"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 151; continue 'run; }
pc = 143; continue 'run;
}
143 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m15, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
151 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/Year"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 165; continue 'run; }
pc = 157; continue 'run;
}
157 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m16, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
165 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/YearMonth"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 179; continue 'run; }
pc = 171; continue 'run;
}
171 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m17, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
179 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/ZoneId"));
if Rt::strings_equal(&s0a, &s1a) { pc = 191; continue 'run; }
pc = 185; continue 'run;
}
185 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/ZoneOffset"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 199; continue 'run; }
pc = 191; continue 'run;
}
191 => {
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m18, &[]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
199 => {
s0a = l3a.clone();
s1a = Some(Obj::class("java/time/ZonedDateTime"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 211; continue 'run; }
pc = 205; continue 'run;
}
205 => {
s0a = l1a.clone();
s0a = rt.init("com/google/gson/internal/bind/JavaTimeTypeAdapters").and_then(|()| rt.enter(crate::m1_library_gson::c122::m19, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
pc = 211; continue 'run;
}
211 => {
s0a = l4a.clone();
l5a = s0a.take();
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/bind/JavaTimeTypeAdapters$14",
    super_name: "java/lang/Object",
    interfaces: &["com/google/gson/TypeAdapterFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken;)Lcom/google/gson/TypeAdapter;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/gson/Gson;Lcom/google/gson/reflect/TypeToken<TT;>;)Lcom/google/gson/TypeAdapter<TT;>;"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
