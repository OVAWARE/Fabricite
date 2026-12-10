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
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "curr", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 18; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 1i32;
pc = 19; continue 'run;
}
18 => {
s0i = 0i32;
pc = 19; continue 'run;
}
19 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "a", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", &s3a, Value::I(s4i))?;
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "curr", &s2a, Value::I(s3i))?;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "curr", "I", &s0a)?.i();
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
s1i = -1i32;
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "curr", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s0a)?.r();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", "I", &s1a)?.i();
s2i = s1i; s1a = s0a.clone(); s0i = s2i; 
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", &s1a, Value::I(s2i))?;
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", &s2a, Value::I(s3i))?;
s0i = s0i.wrapping_sub(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "a", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "a", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s3a)?.i();
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "a", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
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
s0i = l1i;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", "I", &s1a)?.i();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s2a)?.i();
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l1i = s0i;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s1a)?.i();
s2i = l1i;
s1i = s1i.wrapping_add(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", &s0a, Value::I(s1i))?;
s0i = l1i;
if s0i == 0 { pc = 72; continue 'run; }
pc = 62; continue 'run;
}
62 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "curr", &s0a, Value::I(s1i))?;
pc = 72; continue 'run;
}
72 => {
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "a", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
pc = 8; continue 'run;
}
8 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "this$0", "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 44; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/objects/ObjectArraySet$1", "next", &s3a, Value::I(s4i))?;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 8; continue 'run;
}
44 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectArraySet$1",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectArraySet;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(I)I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "curr", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "next", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectArraySet;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] },
    record: &[],
};
