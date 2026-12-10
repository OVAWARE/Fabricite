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
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("it/unimi/dsi/fastutil/longs/LongArrayList")?;
s2a = s1a.clone(); 
rt.enter(::calcite_conformance_m11_library_fastutil::m11_library_fastutil::c8795::m5, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$LongListCollector", "values", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$LongListCollector", "values", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s0a)?.r();
s1i = 0i32;
s2a = l1a.clone();
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList", "addElements", "(I[J)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "net/minecraft/nbt/LongTag"));
if s0i == 0 { pc = 26; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "net/minecraft/nbt/LongTag")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$LongListCollector", "values", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s0a)?.r();
s1a = l2a.clone();
s1j = rt.invoke(Call::Virtual, "net/minecraft/nbt/LongTag", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList", "add", "(J)Z", &[Value::R(s0a.clone()), Value::J(s1j)])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
26 => {
s0a = rt.new_object("net/minecraft/nbt/NbtOps$GenericListCollector")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/NbtOps$LongListCollector", "values", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s2a)?.r();
rt.enter(crate::m15_library_server::c35::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtOps$GenericListCollector", "accept", "(Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/NbtOps$ListCollector;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/LongArrayTag")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("net/minecraft/nbt/NbtOps$LongListCollector", "values", "Lit/unimi/dsi/fastutil/longs/LongArrayList;", &s2a)?.r();
s2a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList", "toLongArray", "()[J", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m15_library_server::c25::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/NbtOps$LongListCollector",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/NbtOps$ListCollector"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([J)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/NbtOps$ListCollector;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "result", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "values", descriptor: "Lit/unimi/dsi/fastutil/longs/LongArrayList;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
