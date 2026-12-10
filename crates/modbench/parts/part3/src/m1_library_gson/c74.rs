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
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s1a)?.r();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "header", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "lastReturned", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s1a)?.r();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s1a)?.i();
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "expectedModCount", &s0a, Value::I(s1i))?;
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
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s1a)?.r();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "header", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 18; continue 'run; }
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
let mut l1a: Ref = None;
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
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s1a)?.r();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap", "header", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 24; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
24 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s0a)?.r();
s0i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "expectedModCount", "I", &s1a)?.i();
if s0i == s1i { pc = 46; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = rt.new_object("java/util/ConcurrentModificationException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ConcurrentModificationException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
46 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$Node", "next", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "next", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "lastReturned", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "lastReturned", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s0a)?.r();
if s0a.is_some() { pc = 15; continue 'run; }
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
s0a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "lastReturned", "Lcom/google/gson/internal/LinkedTreeMap$Node;", &s1a)?.r();
s2i = 1i32;
rt.invoke(Call::Virtual, "com/google/gson/internal/LinkedTreeMap", "removeInternal", "(Lcom/google/gson/internal/LinkedTreeMap$Node;Z)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = None;
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "lastReturned", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "this$0", "Lcom/google/gson/internal/LinkedTreeMap;", &s1a)?.r();
s1i = rt.get_field("com/google/gson/internal/LinkedTreeMap", "modCount", "I", &s1a)?.i();
rt.put_field("com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator", "expectedModCount", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/LinkedTreeMap$LinkedTreeMapIterator",
    super_name: "java/lang/Object",
    interfaces: &["java/util/Iterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/gson/internal/LinkedTreeMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasNext", descriptor: "()Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "nextNode", descriptor: "()Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x10, signature: Some("()Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "()V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "next", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "lastReturned", descriptor: "Lcom/google/gson/internal/LinkedTreeMap$Node;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Lcom/google/gson/internal/LinkedTreeMap$Node<TK;TV;>;"), annotations: &[] } }, FieldInfo { name: "expectedModCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/gson/internal/LinkedTreeMap;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/Iterator<TT;>;"), annotations: &[] },
    record: &[],
};
