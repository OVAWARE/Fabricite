#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
s2i = l2i;
rt.enter(crate::m11_library_fastutil::c1587::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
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
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList", "a", "[B", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s1i = l1i;
s2i = l2i;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "add", "(IB)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s1i = l1i;
s2i = l2i;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "set", "(IB)B", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s1i = l1i;
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "removeByte", "(I)B", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList", "a", "[B", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s1a)?.i();
s2a = l0a.clone();
s3a = l0a.clone();
s4a = s3a.clone(); 
s4i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", "I", &s4a)?.i();
s5i = s4i; s4a = s3a.clone(); s3i = s5i; 
s6i = 1i32;
s5i = s5i.wrapping_add(s6i);
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", &s4a, Value::I(s5i))?;
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "lastReturned", &s3a, Value::I(s4i))?;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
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
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList", "a", "[B", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s1a)?.i();
s2a = l0a.clone();
s3a = l0a.clone();
s4a = s3a.clone(); 
s4i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", "I", &s4a)?.i();
s5i = 1i32;
s4i = s4i.wrapping_sub(s5i);
s5i = s4i; s4a = s3a.clone(); s3i = s5i; 
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", &s4a, Value::I(s5i))?;
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "lastReturned", &s3a, Value::I(s4i))?;
s1i = s1i.wrapping_add(s2i);
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6i: i32 = 0i32;
let mut s7i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "this$0", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList", "a", "[B", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "to", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
l3i = s0i;
pc = 27; continue 'run;
}
27 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i >= s1i { pc = 70; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "this$1", "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", &s2a)?.r();
s2i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList", "from", "I", &s2a)?.i();
s3a = l0a.clone();
s4a = l0a.clone();
s5a = s4a.clone(); 
s5i = rt.get_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", "I", &s5a)?.i();
s6i = s5i; s5a = s4a.clone(); s4i = s6i; 
s7i = 1i32;
s6i = s6i.wrapping_add(s7i);
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "pos", &s5a, Value::I(s6i))?;
s5i = s4i; s4a = s3a.clone(); s3i = s5i; 
rt.put_field("it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "lastReturned", &s4a, Value::I(s5i))?;
s2i = s2i.wrapping_add(s3i);
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/bytes/ByteConsumer", "accept", "(B)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 27; continue 'run;
}
70 => {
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
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/bytes/ByteConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator", "forEachRemaining", "(Lit/unimi/dsi/fastutil/bytes/ByteConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/bytes/ByteArrayList$SubList$SubListIterator",
    super_name: "it/unimi/dsi/fastutil/bytes/ByteIterators$AbstractIndexBasedListIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)B", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(IB)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(IB)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(I)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getMaxPos", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextByte", descriptor: "()B", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "previousByte", descriptor: "()B", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteConsumer;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "this$1", descriptor: "Lit/unimi/dsi/fastutil/bytes/ByteArrayList$SubList;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
