#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("cannot store more than Integer.MAX_VALUE elements"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0i = l1i;
s1i = l0i;
if s0i > s1i { pc = 21; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l0i;
return Ok(Value::I(s0i));
}
21 => {
s0i = l0i;
s1i = l0i;
s2i = 1i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 43; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Integer", "highestOneBit", "(I)I", &[Value::I(s0i)])?.i();
s1i = 1i32;
s0i = s0i.wrapping_shl(s1i as u32);
l2i = s0i;
pc = 43; continue 'run;
}
43 => {
s0i = l2i;
if s0i >= 0 { pc = 50; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 2147483647i32;
l2i = s0i;
pc = 50; continue 'run;
}
50 => {
s0i = l2i;
return Ok(Value::I(s0i));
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
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 32; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 7; continue 'run;
}
32 => {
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
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 23; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/ImmutableCollection$Builder", "add", "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 0; continue 'run;
}
23 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/ImmutableCollection$Builder",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "expandedCapacity", descriptor: "(II)I", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TE;)Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "([Ljava/lang/Object;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: Some("([TE;)Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/lang/Iterable;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<+TE;>;)Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Ljava/util/Iterator;)Lcom/google/common/collect/ImmutableCollection$Builder;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Iterator<+TE;>;)Lcom/google/common/collect/ImmutableCollection$Builder<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "build", descriptor: "()Lcom/google/common/collect/ImmutableCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/google/common/collect/ImmutableCollection<TE;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULT_INITIAL_CAPACITY", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;"],
    meta: Meta { access: 0x421, signature: Some("<E:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[] }] },
    record: &[],
};
