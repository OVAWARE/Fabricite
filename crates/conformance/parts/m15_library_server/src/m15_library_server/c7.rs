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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l2a.clone();
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "pushDepth", "()V", &[Value::R(s0a.clone())])?;
s0a = l1a.clone();
s1a = l2a.clone();
s0a = match rt.init("net/minecraft/nbt/CompoundTag$1").and_then(|()| rt.enter(crate::m15_library_server::c7::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "popDepth", "()V", &[Value::R(s0a.clone())])?;
s0a = l3a.clone();
return Ok(Value::R(s0a.clone()));
}
16 => {
l4a = s0a.take();
s0a = l2a.clone();
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "popDepth", "()V", &[Value::R(s0a.clone())])?;
s0a = l4a.clone();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; s0a = Some(thrown.0); pc = 16; continue 'run; }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1j = 48i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = rt.init("com/google/common/collect/Maps").and_then(|()| rt.enter(::calcite_conformance_m7_library_guava_33_6_0_jre::m7_library_guava_33_6_0_jre::c825::m6, &[]))?.r();
l2a = s0a.take();
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readByte", "()B", &[Value::R(s0a.clone())])?.i();
s1i = s0i; 
l3i = s1i;
if s0i == 0 { pc = 65; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/CompoundTag$1").and_then(|()| rt.enter(crate::m15_library_server::c7::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l4a = s0a.take();
s0i = l3i;
s0a = rt.init("net/minecraft/nbt/TagTypes").and_then(|()| rt.enter(crate::m15_library_server::c86::m1, &[Value::I(s0i)]))?.r();
s1a = l4a.clone();
s2a = l0a.clone();
s3a = l1a.clone();
s0a = rt.init("net/minecraft/nbt/CompoundTag").and_then(|()| rt.enter(crate::m15_library_server::c9::m58, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
l5a = s0a.take();
s0a = l2a.clone();
s1a = l4a.clone();
s2a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
if s0a.is_some() { pc = 62; continue 'run; }
pc = 55; continue 'run;
}
55 => {
s0a = l1a.clone();
s1j = 36i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
pc = 62; continue 'run;
}
62 => {
pc = 11; continue 'run;
}
65 => {
s0a = rt.new_object("net/minecraft/nbt/CompoundTag")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m15_library_server::c9::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
s1j = 28i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = l1a.clone();
s1j = 2i64;
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s2j = s2i as i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(JJ)V", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("COMPOUND"));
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
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag$1", "load", "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/CompoundTag$1",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/TagType$VariableSize"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadCompound", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/StreamTagVisitor;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseCompound", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/StreamTagVisitor;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readString", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Ljava/lang/String;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPrettyName", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lnet/minecraft/nbt/TagType$VariableSize<Lnet/minecraft/nbt/CompoundTag;>;"), annotations: &[] },
    record: &[],
};
