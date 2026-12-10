#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", &s0a, Value::R(s1a.clone()))?;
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
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", "Ljava/lang/String;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("org/spongepowered/configurate/loader/CommentHandlers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c42::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i != 0 { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
13 => {
s0i = 1i32;
l2i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = l4a.clone();
if s0a.is_none() { pc = 183; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l2i;
if s0i == 0 { pc = 77; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 65; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l4a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 32i32;
if s0i != s1i { pc = 65; continue 'run; }
pc = 57; continue 'run;
}
57 => {
s0a = l4a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
pc = 65; continue 'run;
}
65 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = 0i32;
l2i = s0i;
pc = 174; continue 'run;
}
77 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", "Ljava/lang/String;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 161; continue 'run; }
pc = 92; continue 'run;
}
92 => {
s0a = l4a.clone();
s1a = l4a.clone();
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", "Ljava/lang/String;", &s2a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "indexOf", "(Ljava/lang/String;)I", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 137; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l4a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 32i32;
if s0i != s1i { pc = 137; continue 'run; }
pc = 129; continue 'run;
}
129 => {
s0a = l4a.clone();
s1i = 1i32;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l4a = s0a.take();
pc = 137; continue 'run;
}
137 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 151; continue 'run; }
pc = 144; continue 'run;
}
144 => {
s0a = l3a.clone();
s1a = Some(rt.intern("\n"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 151; continue 'run;
}
151 => {
s0a = l3a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 174; continue 'run;
}
161 => {
s0a = l4a.clone();
s0i = rt.init("org/spongepowered/configurate/util/Strings").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c195::m2, &[Value::R(s0a.clone())]))?.i();
if s0i == 0 { pc = 172; continue 'run; }
pc = 169; continue 'run;
}
169 => {
pc = 183; continue 'run;
}
172 => {
s0a = None;
return Ok(Value::R(s0a.clone()));
}
174 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/io/BufferedReader", "readLine", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 29; continue 'run;
}
183 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 197; continue 'run; }
pc = 190; continue 'run;
}
190 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 198; continue 'run;
}
197 => {
s0a = None;
pc = 198; continue 'run;
}
198 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c41::m3, descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false }, vec![Value::R(s1a.clone())]);
s0a = rt.invoke(Call::Interface, "java/util/stream/Stream", "map", "(Ljava/util/function/Function;)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 39; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1i = 0i32;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 32i32;
if s0i != s1i { pc = 39; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
39 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler", "commentPrefix", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(" "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/loader/CommentHandlers$AbstractPrefixHandler",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/loader/CommentHandler"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "extractHeader", descriptor: "(Ljava/io/BufferedReader;)Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toComment", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<Ljava/lang/String;>;)Ljava/util/stream/Stream<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$toComment$0", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "commentPrefix", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/Immutable;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/Immutable;", values: &[] }] },
    record: &[],
};
