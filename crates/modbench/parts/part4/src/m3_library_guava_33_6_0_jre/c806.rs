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
rt.put_field("com/google/common/collect/Maps$IteratorBasedAbstractMap$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.enter(crate::m3_library_guava_33_6_0_jre::c792::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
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
s0a = rt.get_field("com/google/common/collect/Maps$IteratorBasedAbstractMap$1", "this$0", "Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("com/google/common/collect/Maps$IteratorBasedAbstractMap$1", "this$0", "Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$IteratorBasedAbstractMap", "entryIterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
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
s0a = rt.get_field("com/google/common/collect/Maps$IteratorBasedAbstractMap$1", "this$0", "Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/Maps$IteratorBasedAbstractMap", "entrySpliterator", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.get_field("com/google/common/collect/Maps$IteratorBasedAbstractMap$1", "this$0", "Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;", &s0a)?.r();
s1a = l1a.clone();
rt.invoke(Call::Virtual, "com/google/common/collect/Maps$IteratorBasedAbstractMap", "forEachEntry", "(Ljava/util/function/Consumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Maps$IteratorBasedAbstractMap$1",
    super_name: "com/google/common/collect/Maps$EntrySet",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "map", descriptor: "()Ljava/util/Map;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("()Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Iterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Spliterator<Ljava/util/Map$Entry<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEach", descriptor: "(Ljava/util/function/Consumer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/function/Consumer<-Ljava/util/Map$Entry<TK;TV;>;>;)V"), annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "this$0", descriptor: "Lcom/google/common/collect/Maps$IteratorBasedAbstractMap;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Lcom/google/common/collect/Maps$EntrySet<TK;TV;>;"), annotations: &[] },
    record: &[],
};
