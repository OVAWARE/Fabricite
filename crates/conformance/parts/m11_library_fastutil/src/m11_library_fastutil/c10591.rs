#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.enter(crate::m11_library_fastutil::c10590::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "minPos", "I", &s1a)?.i();
if s0i <= s1i { pc = 15; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0i = 1i32;
pc = 16; continue 'run;
}
15 => {
s0i = 0i32;
pc = 16; continue 'run;
}
16 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "hasPrevious", "()Z", &[Value::R(s0a.clone())])?.i();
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
s1a = l0a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s3a)?.i();
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", &s3a, Value::I(s4i))?;
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "lastReturned", &s2a, Value::I(s3i))?;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s0a)?.i();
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
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s0a)?.i();
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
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
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", &s2a, Value::I(s3i))?;
s2a = l1a.clone();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "add", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "lastReturned", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "lastReturned", "I", &s0a)?.i();
s1i = -1i32;
if s0i != s1i { pc = 16; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
16 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "lastReturned", "I", &s1a)?.i();
s2a = l1a.clone();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "set", "(ILjava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 31; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Argument must be nonnegative: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
31 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "minPos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
l2i = s0i;
s0i = l1i;
s1i = l2i;
if s0i >= s1i { pc = 59; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", &s0a, Value::I(s1i))?;
pc = 69; continue 'run;
}
59 => {
s0i = l2i;
l1i = s0i;
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "minPos", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", &s0a, Value::I(s1i))?;
pc = 69; continue 'run;
}
69 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "pos", "I", &s1a)?.i();
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator", "lastReturned", &s0a, Value::I(s1i))?;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedListIterator",
    super_name: "it/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedIterator",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectListIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(II)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(ITK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(ILjava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: Some("(ITK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "hasPrevious", descriptor: "()Z", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "previous", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "nextIndex", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "previousIndex", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "add", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "set", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "back", descriptor: "(I)I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<K:Ljava/lang/Object;>Lit/unimi/dsi/fastutil/objects/ObjectIterators$AbstractIndexBasedIterator<TK;>;Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] },
    record: &[],
};
