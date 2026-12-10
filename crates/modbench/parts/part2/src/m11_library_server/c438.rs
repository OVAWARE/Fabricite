#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Empty value list"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/Object;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
l3a = s0a.take();
s0a = l3a.clone();
s1a = None;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([Ljava/lang/Object;Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 41; continue 'run;
}
41 => {
s0i = l6i;
s1i = l5i;
if s0i >= s1i { pc = 144; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l4a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l0a.clone();
s1a = l7a.clone();
s0i = rt.invoke(Call::Interface, "java/util/function/ToIntFunction", "applyAsInt", "(Ljava/lang/Object;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l8i = s0i;
s0i = l8i;
if s0i < 0 { pc = 76; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0i = l8i;
s1i = l2i;
if s0i < s1i { pc = 96; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2i = l8i;
s3a = l7a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.concat("Values are not continous, found index \u{1} for value \u{1}", &[], &[(b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
96 => {
s0a = l3a.clone();
s1i = l8i;
s0a = rt.array_load(&s0a, s1i)?.r();
l9a = s0a.take();
s0a = l9a.clone();
if s0a.is_none() { pc = 132; continue 'run; }
pc = 107; continue 'run;
}
107 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2i = l8i;
s3a = l7a.clone();
s3a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s4a = l9a.clone();
s4a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s2a = rt.concat("Duplicate entry on id \u{1}: current=\u{1}, previous=\u{1}", &[], &[(b'I', Value::I(s2i)), (b'L', Value::R(s3a.clone())), (b'L', Value::R(s4a.clone()))])?;
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
132 => {
s0a = l3a.clone();
s1i = l8i;
s2a = l7a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l6i = l6i.wrapping_add(1i32);
pc = 41; continue 'run;
}
144 => {
s0i = 0i32;
l4i = s0i;
pc = 147; continue 'run;
}
147 => {
s0i = l4i;
s1i = l2i;
if s0i >= s1i { pc = 181; continue 'run; }
pc = 153; continue 'run;
}
153 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 175; continue 'run; }
pc = 160; continue 'run;
}
160 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2i = l4i;
s2a = rt.concat("Missing value at index: \u{1}", &[], &[(b'I', Value::I(s2i))])?;
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
175 => {
l4i = l4i.wrapping_add(1i32);
pc = 147; continue 'run;
}
181 => {
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("net/minecraft/util/ByIdMap").and_then(|()| rt.enter(crate::m11_library_server::c438::m3, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.array_length(&s0a)?;
l4i = s0i;
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/util/ByIdMap$OutOfBoundsStrategy", "ordinal", "()I", &[Value::R(s0a.clone())])?.i();
pc = match s0i { 0i32 => 50, 1i32 => 68, 2i32 => 79, _ => 40 }; continue 'run;
}
40 => {
s0a = rt.new_object("java/lang/MatchException")?;
s1a = s0a.clone(); 
s2a = None;
s3a = None;
rt.invoke(Call::Special, "java/lang/MatchException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
50 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
l5a = s0a.take();
s0i = l4i;
s1a = l3a.clone();
s2a = l5a.clone();
s0a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c438::m7, descriptor: "(I[Ljava/lang/Object;Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true }, vec![Value::I(s0i), Value::R(s1a.clone()), Value::R(s2a.clone())]);
pc = 87; continue 'run;
}
68 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c438::m6, descriptor: "([Ljava/lang/Object;II)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone()), Value::I(s1i)]);
pc = 87; continue 'run;
}
79 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.make_lambda("java/util/function/IntFunction", "apply", "(I)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c438::m5, descriptor: "([Ljava/lang/Object;II)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone()), Value::I(s1i)]);
pc = 87; continue 'run;
}
87 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
s2i = 0i32;
s3i = l1i;
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m12, &[Value::I(s1i), Value::I(s2i), Value::I(s3i)]))?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
s2i = l1i;
s1i = rt.init("net/minecraft/util/Mth").and_then(|()| rt.enter(crate::m11_library_server::c523::m28, &[Value::I(s1i), Value::I(s2i)]))?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l3i;
if s0i < 0 { pc = 15; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l3i;
s1i = l0i;
if s0i >= s1i { pc = 15; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l1a.clone();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
pc = 16; continue 'run;
}
15 => {
s0a = l2a.clone();
pc = 16; continue 'run;
}
16 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/util/ByIdMap",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "createMap", descriptor: "(Ljava/util/function/ToIntFunction;[Ljava/lang/Object;)Ljava/util/function/IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/ToIntFunction<TT;>;[TT;)Ljava/util/function/IntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "sparse", descriptor: "(Ljava/util/function/ToIntFunction;[Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/function/IntFunction;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/ToIntFunction<TT;>;[TT;TT;)Ljava/util/function/IntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createSortedArray", descriptor: "(Ljava/util/function/ToIntFunction;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/ToIntFunction<TT;>;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "continuous", descriptor: "(Ljava/util/function/ToIntFunction;[Ljava/lang/Object;Lnet/minecraft/util/ByIdMap$OutOfBoundsStrategy;)Ljava/util/function/IntFunction;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/ToIntFunction<TT;>;[TT;Lnet/minecraft/util/ByIdMap$OutOfBoundsStrategy;)Ljava/util/function/IntFunction<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$continuous$2", descriptor: "([Ljava/lang/Object;II)Ljava/lang/Object;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$continuous$1", descriptor: "([Ljava/lang/Object;II)Ljava/lang/Object;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$continuous$0", descriptor: "(I[Ljava/lang/Object;Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$sparse$0", descriptor: "(Ljava/util/function/IntFunction;Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
