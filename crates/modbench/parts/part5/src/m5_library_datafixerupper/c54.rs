#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/mojang/serialization/MapLike", "EMPTY", "Lcom/mojang/serialization/MapLike;")?.r();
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
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.init("com/mojang/serialization/MapLike").and_then(|()| rt.enter(crate::m5_library_datafixerupper::c54::m0, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("com/mojang/serialization/MapLike$2")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = l1a.clone();
rt.enter(crate::m5_library_datafixerupper::c110::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/mojang/serialization/MapLike$1")?;
s1a = s0a.clone(); 
rt.enter(crate::m5_library_datafixerupper::c109::m0, &[Value::R(s1a.clone())])?;
rt.put_static("com/mojang/serialization/MapLike", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/MapLike",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "empty", descriptor: "()Lcom/mojang/serialization/MapLike;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/mojang/serialization/MapLike<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)TT;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/Nullable;", values: &[] }] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/String;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;)TT;"), annotations: &[Annotation { descriptor: "Ljavax/annotation/Nullable;", values: &[] }] }, default: None },
        MethodInfo { name: "entries", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<TT;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forMap", descriptor: "(Ljava/util/Map;Lcom/mojang/serialization/DynamicOps;)Lcom/mojang/serialization/MapLike;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Map<TT;TT;>;Lcom/mojang/serialization/DynamicOps<TT;>;)Lcom/mojang/serialization/MapLike<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/mojang/serialization/MapLike;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/mojang/serialization/MapLike<Ljava/lang/Object;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
