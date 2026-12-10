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
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", &s0a, Value::I(s1i))?;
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s0a)?.i();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
if s0i >= s1i { pc = 21; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0i = 1i32;
pc = 22; continue 'run;
}
21 => {
s0i = 0i32;
pc = 22; continue 'run;
}
22 => {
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
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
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
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s2a = s1a.clone(); 
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s2a)?.i();
s3i = s2i; s2a = s1a.clone(); s1i = s3i; 
s4i = 1i32;
s3i = s3i.wrapping_add(s4i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", &s2a, Value::I(s3i))?;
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
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s0a)?.i();
if s0i != 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
15 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s1a)?.i();
s0i = s0i.wrapping_sub(s1i);
l1i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s3a)?.i();
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s1a)?.i();
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s2a)?.r();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s2a)?.r();
s3a = l0a.clone();
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s3a)?.i();
s4i = 1i32;
s3i = s3i.wrapping_sub(s4i);
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
s2a = None;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s1a)?.r();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s1a)?.i();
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
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "value", "[Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1", "pos", &s3a, Value::I(s4i))?;
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 22; continue 'run;
}
52 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection$1",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/ObjectIterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-TV;>;)V"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "pos", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$1", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2ObjectArrayMap$ValuesCollection;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/ObjectIterator<TV;>;"), annotations: &[] },
    record: &[],
};
