#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c9099::m0, &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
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
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/objects/Object2ObjectMap"));
if s0i == 0 { pc = 57; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/Object2ObjectMap")?;
s0a = rt.init("it/unimi/dsi/fastutil/objects/Object2ObjectMaps").and_then(|()| rt.enter(crate::m11_library_fastutil::c10197::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
pc = 15; continue 'run;
}
15 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 54; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 15; continue 'run;
}
54 => {
pc = 116; continue 'run;
}
57 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 76; continue 'run;
}
76 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 116; continue 'run; }
pc = 83; continue 'run;
}
83 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 76; continue 'run;
}
116 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l1i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s0a = rt.init("it/unimi/dsi/fastutil/objects/Object2ObjectMaps").and_then(|()| rt.enter(crate::m11_library_fastutil::c10197::m1, &[Value::R(s0a.clone())]))?.r();
l3a = s0a.take();
pc = 12; continue 'run;
}
12 => {
s0i = l2i;
l2i = l2i.wrapping_add(-1i32);
if s0i == 0 { pc = 39; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l1i;
s1a = l3a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry")?;
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "hashCode", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
l1i = s0i;
pc = 12; continue 'run;
}
39 => {
s0i = l1i;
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
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = l0a.clone();
if !Rt::strings_equal(&s0a, &s1a) { pc = 7; continue 'run; }
pc = 5; continue 'run;
}
5 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
7 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map"));
if s0i != 0 { pc = 16; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
16 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map")?;
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "size", "()I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i == s1i { pc = 36; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
36 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "object2ObjectEntrySet", "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", &[Value::R(s0a.clone())])?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectSet", "containsAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("it/unimi/dsi/fastutil/objects/Object2ObjectMaps").and_then(|()| rt.enter(crate::m11_library_fastutil::c10197::m1, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap", "size", "()I", &[Value::R(s0a.clone())])?.i();
l3i = s0i;
s0i = 1i32;
l5i = s0i;
s0a = l1a.clone();
s1a = Some(rt.intern("{"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
28 => {
s0i = l3i;
l3i = l3i.wrapping_add(-1i32);
if s0i == 0 { pc = 146; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0i = l5i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 0i32;
l5i = s0i;
pc = 53; continue 'run;
}
46 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 53; continue 'run;
}
53 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 85; continue 'run; }
pc = 75; continue 'run;
}
75 => {
s0a = l1a.clone();
s1a = Some(rt.intern("(this map)"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 100; continue 'run;
}
85 => {
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 100; continue 'run;
}
100 => {
s0a = l1a.clone();
s1a = Some(rt.intern("=>"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 128; continue 'run; }
pc = 118; continue 'run;
}
118 => {
s0a = l1a.clone();
s1a = Some(rt.intern("(this map)"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
128 => {
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/Object2ObjectMap$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
146 => {
s0a = l1a.clone();
s1a = Some(rt.intern("}"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectMap",
    super_name: "it/unimi/dsi/fastutil/objects/AbstractObject2ObjectFunction",
    interfaces: &["it/unimi/dsi/fastutil/objects/Object2ObjectMap", "java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsKey", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsValue", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isEmpty", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSet;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSet<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectCollection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectCollection<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "putAll", descriptor: "(Ljava/util/Map;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<+TK;+TV;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "values", descriptor: "()Ljava/util/Collection;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "keySet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(-4940583368468432370)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>Lit/unimi/dsi/fastutil/objects/AbstractObject2ObjectFunction<TK;TV;>;Lit/unimi/dsi/fastutil/objects/Object2ObjectMap<TK;TV;>;Ljava/io/Serializable;"), annotations: &[] },
    record: &[],
};
