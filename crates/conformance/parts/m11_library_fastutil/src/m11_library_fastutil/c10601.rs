#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l3i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("The maximum number of elements ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l3i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l2i;
if s0i < 0 { pc = 48; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = l2i;
s1i = l3i;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 56; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0i = l3i;
l4i = s0i;
pc = 59; continue 'run;
}
59 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 91; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l1a.clone();
s1i = l2i;
l2i = l2i.wrapping_add(1i32);
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 59; continue 'run;
}
91 => {
s0i = l3i;
s1i = l4i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s3a = l1a.clone();
s3i = rt.array_length(&s3a)?;
s0i = rt.init("it/unimi/dsi/fastutil/objects/ObjectIterators").and_then(|()| rt.enter(crate::m11_library_fastutil::c10601::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m26(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectIterators$UnmodifiableIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c10599::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectIterators$EmptyIterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c10593::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectIterators", "EMPTY_ITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectIterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptyIterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([Ljava/lang/Object;II)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;[Ljava/lang/Object;II)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;[TK;II)I"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;[Ljava/lang/Object;)I", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;[TK;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;I)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;I)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;)[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;)[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;[[Ljava/lang/Object;JJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;[[TK;JJ)J"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;[[Ljava/lang/Object;)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;[[TK;)J"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;Lit/unimi/dsi/fastutil/objects/ObjectCollection;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Lit/unimi/dsi/fastutil/objects/ObjectCollection<-TK;>;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrapBig", descriptor: "(Ljava/util/Iterator;J)[[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;J)[[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrapBig", descriptor: "(Ljava/util/Iterator;)[[Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<+TK;>;)[[TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Ljava/util/Iterator;Lit/unimi/dsi/fastutil/objects/ObjectCollection;)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Lit/unimi/dsi/fastutil/objects/ObjectCollection<-TK;>;)J"), annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Ljava/util/Iterator;Lit/unimi/dsi/fastutil/objects/ObjectCollection;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Lit/unimi/dsi/fastutil/objects/ObjectCollection<-TK;>;I)I"), annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Ljava/util/Iterator;Lit/unimi/dsi/fastutil/objects/ObjectCollection;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Lit/unimi/dsi/fastutil/objects/ObjectCollection<-TK;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Ljava/util/Iterator;I)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;I)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Ljava/util/Iterator;)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asObjectIterator", descriptor: "(Ljava/util/Iterator;)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asObjectIterator", descriptor: "(Ljava/util/ListIterator;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/ListIterator<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "any", descriptor: "(Ljava/util/Iterator;Ljava/util/function/Predicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Ljava/util/function/Predicate<-TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "all", descriptor: "(Ljava/util/Iterator;Ljava/util/function/Predicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Ljava/util/function/Predicate<-TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/util/Iterator;Ljava/util/function/Predicate;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Iterator<TK;>;Ljava/util/function/Predicate<-TK;>;)I"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/objects/ObjectIterator;)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/objects/ObjectIterator;II)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;II)Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: Some(m26 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator;)Lit/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectBidirectionalIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectListIterator;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectListIterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ITERATOR", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectIterators$EmptyIterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
