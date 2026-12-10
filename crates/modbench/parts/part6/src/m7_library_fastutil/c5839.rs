#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "from", "I", &s1a)?.i();
rt.enter(crate::m7_library_fastutil::c6033::m0, &[Value::R(s0a.clone()), Value::I(s1i)])?;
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
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
s2i = l3i;
rt.enter(crate::m7_library_fastutil::c6033::m1, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "to", "I", &s0a)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0f: f32 = 0f32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
s1i = l1i;
s0f = rt.array_load(&s0a, s1i)?.f();
return Ok(Value::F(s0f));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", &s2a)?.r();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m7_library_fastutil::c5839::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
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
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "getMaxPos", "()I", &[Value::R(s1a.clone())])?.i();
if s0i < s1i { pc = 13; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
13 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s1a)?.r();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", &s3a, Value::I(s4i))?;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
s0i = 1i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1f: f32 = 0f32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "this$1", "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/floats/FloatArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList", "a", "[F", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "getMaxPos", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i >= s1i { pc = 46; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "pos", &s3a, Value::I(s4i))?;
s1f = rt.array_load(&s1a, s2i)?.f();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatConsumer", "accept", "(F)V", &[Value::R(s0a.clone()), Value::F(s1f)])?;
pc = 16; continue 'run;
}
46 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "makeForSplit", "(II)Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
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
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/floats/FloatConsumer")?;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator", "tryAdvance", "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator",
    super_name: "it/unimi/dsi/fastutil/floats/FloatSpliterators$LateBindingSizeIndexBasedSpliterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;II)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMaxPosFromBackingStore", descriptor: "()I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)F", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "(II)Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList$SubListSpliterator;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "(II)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "tryAdvance", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "this$1", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatArrayList$SubList;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
