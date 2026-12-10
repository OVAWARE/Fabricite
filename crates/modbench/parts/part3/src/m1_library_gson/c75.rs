#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "allowNullValue", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l0a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); s2a = s1a.clone(); s1a = s3a.clone(); 
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", &s2a, Value::R(s3a.clone()))?;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "next", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "parent", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "key", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "allowNullValue", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "height", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", &s0a, Value::R(s1a.clone()))?;
s0a = l5a.clone();
s1a = l0a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l4a.clone();
s1a = l0a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "prev", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "allowNullValue", "Z", &s0a)?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("java/lang/NullPointerException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("value == null"));
rt.invoke(Call::Special, "java/lang/NullPointerException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$Node", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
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
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map$Entry"));
if s0i == 0 { pc = 88; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 31; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 86; continue 'run; }
pc = 28; continue 'run;
}
28 => {
pc = 47; continue 'run;
}
31 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 66; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
if s0a.is_some() { pc = 86; continue 'run; }
pc = 63; continue 'run;
}
63 => {
pc = 82; continue 'run;
}
66 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 86; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = 1i32;
pc = 87; continue 'run;
}
86 => {
s0i = 0i32;
pc = 87; continue 'run;
}
87 => {
return Ok(Value::I(s0i));
}
88 => {
s0i = 0i32;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s0a)?.r();
if s0a.is_some() { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
pc = 18; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s0a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = 18; continue 'run;
}
18 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s1a)?.r();
if s1a.is_some() { pc = 29; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s1i = 0i32;
pc = 36; continue 'run;
}
29 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
pc = 36; continue 'run;
}
36 => {
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "key", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "value", "Ljava/lang/Object;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "left", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
21 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
if s0a.is_none() { pc = 21; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
l1a = s0a.take();
s0a = l1a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "right", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l2a = s0a.take();
pc = 7; continue 'run;
}
21 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/LinkedTreeMap$Node",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Map$Entry"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ZLcom/google/gson/internal/LinkedTreeMap$Node;Ljava/lang/Object;Lcom/google/gson/internal/LinkedTreeMap$Node;Lcom/google/gson/internal/LinkedTreeMap$Node;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(ZLcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;TK;Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(TV;)TV;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "first", descriptor: "()Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "last", descriptor: "()Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "parent", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "left", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "right", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "next", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "prev", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "key", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x10, signature: Some("TK;"), annotations: &[] } }, FieldInfo { name: "allowNullValue", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }, FieldInfo { name: "value", descriptor: "Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("TV;"), annotations: &[] } }, FieldInfo { name: "height", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Map$Entry<TK;TV;>;"), annotations: &[] },
    record: &[],
};
