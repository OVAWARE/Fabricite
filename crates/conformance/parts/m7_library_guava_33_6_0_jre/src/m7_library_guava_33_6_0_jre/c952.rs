#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "com/google/common/collect/Multimap", "asMap", "()Ljava/util/Map;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "com/google/common/collect/Multimap", "asMap", "()Ljava/util/Map;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 126; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l3a = s0a.take();
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeObject", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/util/Collection")?;
s1i = rt.invoke(Call::Interface, "java/util/Collection", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
s0a = rt.invoke(Call::Interface, "java/util/Collection", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 95; continue 'run;
}
95 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 123; continue 'run; }
pc = 105; continue 'run;
}
105 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = l1a.clone();
s1a = l5a.clone();
rt.invoke(Call::Virtual, "java/io/ObjectOutputStream", "writeObject", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 95; continue 'run;
}
123 => {
pc = 32; continue 'run;
}
126 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Serialization",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeMap", descriptor: "(Ljava/util/Map;Ljava/io/ObjectOutputStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;Ljava/io/ObjectOutputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMap", descriptor: "(Ljava/util/Map;Ljava/io/ObjectInputStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;Ljava/io/ObjectInputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMap", descriptor: "(Ljava/util/Map;Ljava/io/ObjectInputStream;I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/Map<TK;TV;>;Ljava/io/ObjectInputStream;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "writeMultiset", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/io/ObjectOutputStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Ljava/io/ObjectOutputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMultiset", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/io/ObjectInputStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Ljava/io/ObjectInputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMultiset", descriptor: "(Lcom/google/common/collect/Multiset;Ljava/io/ObjectInputStream;I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(Lcom/google/common/collect/Multiset<TE;>;Ljava/io/ObjectInputStream;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "writeMultimap", descriptor: "(Lcom/google/common/collect/Multimap;Ljava/io/ObjectOutputStream;)V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/google/common/collect/Multimap<TK;TV;>;Ljava/io/ObjectOutputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMultimap", descriptor: "(Lcom/google/common/collect/Multimap;Ljava/io/ObjectInputStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/google/common/collect/Multimap<TK;TV;>;Ljava/io/ObjectInputStream;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "populateMultimap", descriptor: "(Lcom/google/common/collect/Multimap;Ljava/io/ObjectInputStream;I)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/google/common/collect/Multimap<TK;TV;>;Ljava/io/ObjectInputStream;I)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtIncompatible;", "Lcom/google/common/annotations/J2ktIncompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
