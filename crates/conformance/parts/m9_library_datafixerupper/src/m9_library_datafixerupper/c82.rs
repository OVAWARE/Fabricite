#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonArray")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c16::m0, &[Value::R(s2a.clone())])?;
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("com/mojang/serialization/JsonOps$ArrayBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/JsonOps", "INSTANCE", "Lcom/mojang/serialization/JsonOps;")?.r();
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/serialization/JsonOps$ArrayBuilder", "builder", "Lcom/mojang/serialization/DataResult;", &s1a)?.r();
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c82::m13, descriptor: "(Lcom/google/gson/JsonArray;Lcom/google/gson/JsonElement;)Lcom/google/gson/JsonArray;", is_static: true }, vec![]);
s3a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "apply2stable", "(Ljava/util/function/BiFunction;Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.put_field("com/mojang/serialization/JsonOps$ArrayBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/serialization/JsonOps$ArrayBuilder", "builder", "Lcom/mojang/serialization/DataResult;", &s0a)?.r();
s1a = l0a.clone();
s2a = l1a.clone();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/serialization/JsonOps$ArrayBuilder", name: "lambda$build$5", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/JsonArray;)Lcom/mojang/serialization/DataResult;" }, vec![Value::R(s1a.clone()), Value::R(s2a.clone())]);
s0a = rt.invoke(Call::Interface, "com/mojang/serialization/DataResult", "flatMap", "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = rt.new_object("com/google/gson/JsonArray")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c16::m0, &[Value::R(s2a.clone())])?;
s2a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s1a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("com/mojang/serialization/JsonOps$ArrayBuilder", "builder", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/google/gson/JsonElement")?;
s0a = rt.invoke(Call::Virtual, "com/mojang/serialization/JsonOps$ArrayBuilder", "build", "(Lcom/google/gson/JsonElement;)Lcom/mojang/serialization/DataResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/gson/JsonArray"));
if s0i != 0 { pc = 31; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/JsonOps$ArrayBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "empty", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 31; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l1a.clone();
s0a = rt.make_lambda("java/util/function/Supplier", "get", "()Ljava/lang/Object;", Target::Mod { code: crate::m9_library_datafixerupper::c82::m10, descriptor: "(Lcom/google/gson/JsonElement;)Ljava/lang/String;", is_static: true }, vec![Value::R(s0a.clone())]);
s1a = l1a.clone();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
31 => {
s0a = rt.new_object("com/google/gson/JsonArray")?;
s1a = s0a.clone(); 
rt.enter(::calcite_conformance_m5_library_gson::m5_library_gson::c16::m0, &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/mojang/serialization/JsonOps$ArrayBuilder", "ops", "()Lcom/mojang/serialization/DynamicOps;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Interface, "com/mojang/serialization/DynamicOps", "empty", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 60; continue 'run; }
pc = 52; continue 'run;
}
52 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/gson/JsonElement", "getAsJsonArray", "()Lcom/google/gson/JsonArray;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "addAll", "(Lcom/google/gson/JsonArray;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 60; continue 'run;
}
60 => {
s0a = l3a.clone();
s1a = l2a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "addAll", "(Lcom/google/gson/JsonArray;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1a = rt.init("com/mojang/serialization/Lifecycle").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c88::m2, &[]))?.r();
s0a = rt.init("com/mojang/serialization/DataResult").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c64::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0a = rt.concat("Cannot append a list to not a list: \u{1}", &[], &[(b'L', Value::R(s0a.clone()))])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/gson/JsonArray", "add", "(Lcom/google/gson/JsonElement;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/JsonOps$ArrayBuilder",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/serialization/ListBuilder"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ops", descriptor: "()Lcom/mojang/serialization/DynamicOps;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DynamicOps<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/google/gson/JsonElement;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/JsonElement;)Lcom/mojang/serialization/ListBuilder<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<Lcom/google/gson/JsonElement;>;)Lcom/mojang/serialization/ListBuilder<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "withErrorsFrom", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DataResult<*>;)Lcom/mojang/serialization/ListBuilder<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapError", descriptor: "(Ljava/util/function/UnaryOperator;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/UnaryOperator<Ljava/lang/String;>;)Lcom/mojang/serialization/ListBuilder<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Lcom/google/gson/JsonElement;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/google/gson/JsonElement;)Lcom/mojang/serialization/DataResult<Lcom/google/gson/JsonElement;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/ListBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$build$5", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/JsonArray;)Lcom/mojang/serialization/DataResult;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$build$4", descriptor: "(Lcom/google/gson/JsonElement;)Ljava/lang/String;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withErrorsFrom$3", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/google/gson/JsonArray;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$withErrorsFrom$2", descriptor: "(Lcom/google/gson/JsonArray;Ljava/lang/Object;)Lcom/google/gson/JsonArray;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$1", descriptor: "(Lcom/google/gson/JsonArray;Lcom/google/gson/JsonElement;)Lcom/google/gson/JsonArray;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$add$0", descriptor: "(Lcom/google/gson/JsonElement;Lcom/google/gson/JsonArray;)Lcom/google/gson/JsonArray;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "builder", descriptor: "Lcom/mojang/serialization/DataResult;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/mojang/serialization/DataResult<Lcom/google/gson/JsonArray;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lcom/mojang/serialization/ListBuilder<Lcom/google/gson/JsonElement;>;"), annotations: &[] },
    record: &[],
};
