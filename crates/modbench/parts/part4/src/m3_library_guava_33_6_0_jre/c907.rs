#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Static, "java/lang/reflect/Array", "newInstance", "(Ljava/lang/Class;I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/Object;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
if s0i != 0 { pc = 9; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0a = l0a.clone();
pc = 14; continue 'run;
}
9 => {
s0a = l0a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 14; continue 'run;
}
14 => {
l2a = s0a.take();
s0a = l2a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l2i;
if s0i >= s1i { pc = 19; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m2, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l1a = s0a.take();
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l2i;
if s0i <= s1i { pc = 37; continue 'run; }
pc = 31; continue 'run;
}
31 => {
s0a = l1a.clone();
l3a = s0a.take();
s0a = l3a.clone();
s1i = l2i;
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 37; continue 'run;
}
37 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 9; continue 'run;
}
9 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
s0a = l1a.clone();
s1i = l2i;
l2i = l2i.wrapping_add(1i32);
s2a = l4a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 9; continue 'run;
}
37 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m13, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
pc = 2; continue 'run;
}
2 => {
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 21; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s1i = l2i;
s0a = rt.init("com/google/common/collect/ObjectArrays").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c907::m14, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
l2i = l2i.wrapping_add(1i32);
pc = 2; continue 'run;
}
21 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 31; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("at index "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ObjectArrays",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newArray", descriptor: "(Ljava/lang/Class;I)[Ljava/lang/Object;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Class<TT;>;I)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "newArray", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;I)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/lang/Object;[Ljava/lang/Object;Ljava/lang/Class;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;[TT;Ljava/lang/Class<TT;>;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "(Ljava/lang/Object;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/lang/Object;Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>([TT;TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArrayImpl", descriptor: "(Ljava/util/Collection;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<*>;[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArrayImpl", descriptor: "([Ljava/lang/Object;II[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>([Ljava/lang/Object;II[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArrayImpl", descriptor: "(Ljava/util/Collection;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("(Ljava/util/Collection<*>;)[Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "copyAsObjectArray", descriptor: "([Ljava/lang/Object;II)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fillArray", descriptor: "(Ljava/lang/Iterable;[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Iterable<*>;[Ljava/lang/Object;)[Ljava/lang/Object;"), annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([Ljava/lang/Object;II)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkElementsNotNull", descriptor: "([Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x88, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkElementsNotNull", descriptor: "([Ljava/lang/Object;I)[Ljava/lang/Object;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "checkElementNotNull", descriptor: "(Ljava/lang/Object;I)Ljava/lang/Object;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
