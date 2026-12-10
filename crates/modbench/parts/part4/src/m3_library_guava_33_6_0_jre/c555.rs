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
s1i = 4i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m1, &[Value::R(s0a.clone()), Value::I(s1i)])?;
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
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
s1a = rt.new_ref_array("java/lang/Object", s1i)?;
rt.put_field("com/google/common/collect/ImmutableList$Builder", "contents", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableList$Builder", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.init("com/google/common/collect/ImmutableCollection$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m0, &[Value::I(s0i), Value::I(s1i)]))?.i();
l3i = s0i;
s0a = l2a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l3i;
if s0i < s1i { pc = 30; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "copyOnWrite", "Z", &s0a)?.i();
if s0i == 0 { pc = 44; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s1a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s1a.clone()), Value::I(s2i)])?.r();
rt.put_field("com/google/common/collect/ImmutableList$Builder", "contents", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/google/common/collect/ImmutableList$Builder", "copyOnWrite", &s0a, Value::I(s1i))?;
pc = 44; continue 'run;
}
44 => {
return Ok(Value::Void);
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1i = 1i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("com/google/common/collect/ImmutableList$Builder", "size", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l2i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1i = 0i32;
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s3a)?.i();
s4i = l2i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s1a)?.i();
s2i = l2i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("com/google/common/collect/ImmutableList$Builder", "size", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m2, &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l2a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/google/common/collect/ImmutableCollection"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "com/google/common/collect/ImmutableCollection")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s2a = l0a.clone();
s2a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s3a)?.i();
s1i = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection", "copyIntoArray", "([Ljava/lang/Object;I)I", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
rt.put_field("com/google/common/collect/ImmutableList$Builder", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m3_library_guava_33_6_0_jre::c546::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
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

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c115::m51"), &[Value::R(s0a.clone())]))?.r();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s1a)?.r();
s2a = l1a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s2a)?.i();
rt.enter(crate::m3_library_guava_33_6_0_jre::c555::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1i = 1i32;
rt.put_field("com/google/common/collect/ImmutableList$Builder", "copyOnWrite", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s1a)?.i();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/common/collect/ImmutableList$Builder", "copyOnWrite", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s0a)?.r();
s1i = 0i32;
s2a = l0a.clone();
s2i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s2a)?.i();
s3a = l1a.clone();
rt.invoke(Call::Static, "java/util/Arrays", "sort", "([Ljava/lang/Object;IILjava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?;
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/ImmutableList$Builder", "contents", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/google/common/collect/ImmutableList$Builder", "size", "I", &s1a)?.i();
s0a = rt.init("com/google/common/collect/ImmutableList").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c559::m22, &[Value::R(s0a.clone()), Value::I(s1i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableList$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableList$Builder",
    super_name: "com/google/common/collect/ImmutableCollection$Builder",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureRoomFor", descriptor: "(I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TE;)Lcom/google/common/collect/ImmutableList$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: Some("([TE;)Lcom/google/common/collect/ImmutableList$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;I)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableList$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableList$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "combine", descriptor: "(Lcom/google/common/collect/ImmutableList$Builder;)Lcom/google/common/collect/ImmutableList$Builder;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Lcom/google/common/collect/ImmutableList$Builder<TE;>;)Lcom/google/common/collect/ImmutableList$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "buildSorted", descriptor: "(Ljava/util/Comparator;)Lcom/google/common/collect/ImmutableList;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Comparator<-TE;>;)Lcom/google/common/collect/ImmutableList<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "contents", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "size", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "copyOnWrite", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: Some("<E:Ljava/lang/Object;>Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] },
    record: &[],
};
