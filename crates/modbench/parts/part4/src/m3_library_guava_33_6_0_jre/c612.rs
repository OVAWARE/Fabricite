#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c612::m1, &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m1, &[Value::R(s0a.clone())])?;
s0i = l1i;
if s0i <= 0 { pc = 23; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s1a = rt.new_object("com/google/common/collect/ImmutableSet$RegularSetBuilderImpl")?;
s2a = s1a.clone(); 
s3i = l1i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c618::m0, &[Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
pc = 30; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = rt.init("com/google/common/collect/ImmutableSet$EmptySetBuilderImpl").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c614::m0, &[]))?.r();
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
pc = 30; continue 'run;
}
30 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "forceCopy", "Z", &s0a)?.i();
if s0i == 0 { pc = 16; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$Builder", "copy", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "forceCopy", &s0a, Value::I(s1i))?;
pc = 16; continue 'run;
}
16 => {
return Ok(Value::Void);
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
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "copy", "()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$Builder", "copyIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s1a)?.r();
s2a = l1a.clone();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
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
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$Builder", "copyIfNecessary", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s1a)?.r();
s2a = l1a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s2a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "combine", "(Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "forceCopy", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s1a)?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "review", "()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &[Value::R(s1a.clone())])?.r();
rt.put_field("com/google/common/collect/ImmutableSet$Builder", "impl", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$Builder", "impl", "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$SetBuilderImpl", "build", "()Lcom/google/common/collect/ImmutableSet;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSet$Builder",
    super_name: "com/google/common/collect/ImmutableCollection$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forceJdk", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copyIfNecessary", descriptor: "()V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: Some("([TE;)Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableSet$Builder;)Lcom/google/common/collect/ImmutableSet$Builder;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableSet$Builder<TE;>;)Lcom/google/common/collect/ImmutableSet$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "impl", descriptor: "Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: Some("Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] } }, FieldInfo { name: "forceCopy", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] },
    record: &[],
};
