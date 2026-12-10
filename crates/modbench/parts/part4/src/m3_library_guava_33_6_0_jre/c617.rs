#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c620::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "distinct", "I", &s1a)?.i();
s1a = rt.init("com/google/common/collect/Sets").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c979::m9, &[Value::I(s1i)]))?.r();
rt.put_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "delegate", &s0a, Value::R(s1a.clone()))?;
s0i = 0i32;
l2i = s0i;
pc = 18; continue 'run;
}
18 => {
s0i = l2i;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "distinct", "I", &s1a)?.i();
if s0i >= s1i { pc = 51; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "delegate", "Ljava/util/Set;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s1a)?.r();
s2i = l2i;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l2i = l2i.wrapping_add(1i32);
pc = 18; continue 'run;
}
51 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "delegate", "Ljava/util/Set;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Set", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "addDedupedElement", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c617::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "distinct", "I", &s0a)?.i();
pc = match s0i { 0i32 => 32, 1i32 => 36, _ => 49 }; continue 'run;
}
32 => {
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m1, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
36 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.init("com/google/common/collect/ImmutableSet").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c621::m2, &[Value::R(s0a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
49 => {
s0a = rt.new_object("com/google/common/collect/JdkBackedImmutableSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "delegate", "Ljava/util/Set;", &s2a)?.r();
s3a = l0a.clone();
s3a = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "dedupedElements", "[Ljava/lang/Object;", &s3a)?.r();
s4a = l0a.clone();
s4i = rt.get_field("com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl", "distinct", "I", &s4a)?.i();
s3a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s3a.clone()), Value::I(s4i)]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c684::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableSet$JdkBackedSetBuilderImpl",
    super_name: "com/google/common/collect/ImmutableSet$SetBuilderImpl",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TE;)Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableSet;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Lcom/google/common/collect/ImmutableSet<TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "delegate", descriptor: "Ljava/util/Set;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/Set<Ljava/lang/Object;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableSet$SetBuilderImpl<TE;>;"), annotations: &[] },
    record: &[],
};
