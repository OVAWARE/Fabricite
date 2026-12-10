#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Pair")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/datafixers/util/Pair", "first", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/mojang/datafixers/util/Pair", "second", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s1a)?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.concat("(\u{1}, \u{1})", &[], &[(b'L', Value::R(s0a.clone())), (b'L', Value::R(s1a.clone()))])?;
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/mojang/datafixers/util/Pair"));
if s0i != 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/mojang/datafixers/util/Pair")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l0a.clone();
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s1a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 46; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0i = 1i32;
pc = 47; continue 'run;
}
46 => {
s0i = 0i32;
pc = 47; continue 'run;
}
47 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 2i32;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = l0a.clone();
s3a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s3a)?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0i = rt.init("com/google/common/base/Objects").and_then(|()| rt.enter(::calcite_conformance_m7_library_guava_33_6_0_jre::m7_library_guava_33_6_0_jre::c106::m1, &[Value::R(s0a.clone())]))?.i();
return Ok(Value::I(s0i));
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/mojang/datafixers/util/Pair", "first", "Ljava/lang/Object;", &s0a)?.r();
s1a = l1a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/mojang/datafixers/util/Pair", "second", "Ljava/lang/Object;", &s2a)?.r();
s1a = rt.invoke(Call::Interface, "java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.init("com/mojang/datafixers/util/Pair").and_then(|()| rt.enter(crate::m9_library_datafixerupper::c143::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/datafixers/util/Pair")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m9_library_datafixerupper::c143::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/datafixers/util/Pair", name: "getFirst", descriptor: "()Ljava/lang/Object;" }, vec![]);
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "com/mojang/datafixers/util/Pair", name: "getSecond", descriptor: "()Ljava/lang/Object;" }, vec![]);
s0a = rt.invoke(Call::Static, "java/util/stream/Collectors", "toMap", "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/stream/Collector;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/util/Pair",
    super_name: "java/lang/Object",
    interfaces: &["com/mojang/datafixers/kinds/App"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "unbox", descriptor: "(Lcom/mojang/datafixers/kinds/App;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(Lcom/mojang/datafixers/kinds/App<Lcom/mojang/datafixers/util/Pair$Mu<TS;>;TF;>;)Lcom/mojang/datafixers/util/Pair<TF;TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TF;TS;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getFirst", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TF;"), annotations: &[] }, default: None },
        MethodInfo { name: "getSecond", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TS;"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "()Lcom/mojang/datafixers/util/Pair;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/datafixers/util/Pair<TS;TF;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mapFirst", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Pair;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<F2:Ljava/lang/Object;>(Ljava/util/function/Function<-TF;+TF2;>;)Lcom/mojang/datafixers/util/Pair<TF2;TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapSecond", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/datafixers/util/Pair;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<S2:Ljava/lang/Object;>(Ljava/util/function/Function<-TS;+TS2;>;)Lcom/mojang/datafixers/util/Pair<TF;TS2;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>(TF;TS;)Lcom/mojang/datafixers/util/Pair<TF;TS;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toMap", descriptor: "()Ljava/util/stream/Collector;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>()Ljava/util/stream/Collector<Lcom/mojang/datafixers/util/Pair<TF;TS;>;*Ljava/util/Map<TF;TS;>;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "first", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TF;"), annotations: &[] } }, FieldInfo { name: "second", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("TS;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<F:Ljava/lang/Object;S:Ljava/lang/Object;>Ljava/lang/Object;Lcom/mojang/datafixers/kinds/App<Lcom/mojang/datafixers/util/Pair$Mu<TS;>;TF;>;"), annotations: &[] },
    record: &[],
};
