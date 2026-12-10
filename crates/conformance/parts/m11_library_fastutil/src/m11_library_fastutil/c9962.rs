#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap", "object2IntEntrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/objects/Object2IntMap$FastEntrySet"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/Object2IntMap$FastEntrySet")?;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2IntMap$FastEntrySet", "fastIterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
pc = 32; continue 'run;
}
26 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSet", "iterator", "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", &[Value::R(s0a.clone())])?.r();
pc = 32; continue 'run;
}
32 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2IntMaps$EmptyMap")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c9958::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/objects/Object2IntMaps", "EMPTY_MAP", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2IntMaps",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fastIterator", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterator<Lit/unimi/dsi/fastutil/objects/Object2IntMap$Entry<TK;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fastForEach", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;Ljava/util/function/Consumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;Ljava/util/function/Consumer<-Lit/unimi/dsi/fastutil/objects/Object2IntMap$Entry<TK;>;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "fastIterable", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;)Lit/unimi/dsi/fastutil/objects/ObjectIterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterable<Lit/unimi/dsi/fastutil/objects/Object2IntMap$Entry<TK;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyMap", descriptor: "()Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;I)Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;I)Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;Ljava/lang/Integer;)Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;Ljava/lang/Integer;)Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;)Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;)Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntMap;)Lit/unimi/dsi/fastutil/objects/Object2IntMap;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/Object2IntMap<+TK;>;)Lit/unimi/dsi/fastutil/objects/Object2IntMap<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_MAP", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntMaps$EmptyMap;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
