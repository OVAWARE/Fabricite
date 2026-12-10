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
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c9157::m0, &[Value::R(s0a.clone())])?;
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap").and_then(|()| rt.enter(crate::m11_library_fastutil::c10162::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
s1i = -1i32;
if s0i == s1i { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.init("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap").and_then(|()| rt.enter(crate::m11_library_fastutil::c10162::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
l2i = s0i;
s0i = l2i;
s1i = -1i32;
if s0i != s1i { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s4i = l3i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s2a)?.r();
s3i = l2i;
s4i = l3i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c10155::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet$KeySetSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = 0i32;
s4a = l0a.clone();
s4a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s4a)?.r();
s4i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s4a)?.i();
rt.enter(crate::m11_library_fastutil::c10156::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0i = 0i32;
l3i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l4i = s0i;
pc = 19; continue 'run;
}
19 => {
s0i = l3i;
s1i = l4i;
if s0i >= s1i { pc = 40; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2i = l3i;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l3i = l3i.wrapping_add(1i32);
pc = 19; continue 'run;
}
40 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "clear", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "spliterator", "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet", "iterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
rt.enter(crate::m11_library_fastutil::c10157::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$KeySet",
    super_name: "it/unimi/dsi/fastutil/objects/AbstractObjectSet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "clear", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$1;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Lit/unimi/dsi/fastutil/objects/AbstractObjectSet<TK;>;"), annotations: &[] },
    record: &[],
};
