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
s0a = match rt.init("net/minecraft/nbt/ListTag$1").and_then(|()| rt.enter(crate::m11_library_server::c270::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())])) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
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
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s2j: i64 = 0i64;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1j = 36i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readByte", "()B", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0a = l0a.clone();
s0i = rt.init("net/minecraft/nbt/ListTag$1").and_then(|()| rt.enter(crate::m11_library_server::c270::m5, &[Value::R(s0a.clone())]))?.i();
l3i = s0i;
s0i = l2i;
if s0i != 0 { pc = 37; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0i = l3i;
if s0i <= 0 { pc = 37; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = rt.new_object("net/minecraft/nbt/NbtFormatException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Missing type on ListTag"));
rt.enter(crate::m11_library_server::c281::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
37 => {
s0a = l1a.clone();
s1j = 4i64;
s2i = l3i;
s2j = s2i as i64;
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(JJ)V", &[Value::R(s0a.clone()), Value::J(s1j), Value::J(s2j)])?;
s0i = l2i;
s0a = rt.init("net/minecraft/nbt/TagTypes").and_then(|()| rt.enter(crate::m11_library_server::c335::m1, &[Value::I(s0i)]))?.r();
l4a = s0a.take();
s0a = rt.new_object("net/minecraft/nbt/ListTag")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/util/ArrayList")?;
s3a = s2a.clone(); 
s4i = l3i;
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s3a.clone()), Value::I(s4i)])?;
rt.enter(crate::m11_library_server::c272::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 72; continue 'run;
}
72 => {
s0i = l6i;
s1i = l3i;
if s0i >= s1i { pc = 98; continue 'run; }
pc = 78; continue 'run;
}
78 => {
s0a = l5a.clone();
s1a = l4a.clone();
s2a = l0a.clone();
s3a = l1a.clone();
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/TagType", "load", "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/Tag;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "addAndUnwrap", "(Lnet/minecraft/nbt/Tag;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
l6i = l6i.wrapping_add(1i32);
pc = 72; continue 'run;
}
98 => {
s0a = l5a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
if s0i >= 0 { pc = 25; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("net/minecraft/nbt/NbtFormatException")?;
s1a = s0a.clone(); 
s2i = l1i;
s2a = rt.concat("ListTag length cannot be negative: \u{1}", &[], &[(b'I', Value::I(s2i))])?;
rt.enter(crate::m11_library_server::c281::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
25 => {
s0i = l1i;
return Ok(Value::I(s0i));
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
s0a = Some(rt.intern("LIST"));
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
s0a = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag$1", "load", "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/ListTag;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/ListTag$1",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/TagType$VariableSize"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/ListTag;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "loadList", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/ListTag;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parse", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/StreamTagVisitor;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseList", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/StreamTagVisitor;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readListCount", descriptor: "(Ljava/io/DataInput;)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skip", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getName", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPrettyName", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "load", descriptor: "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lnet/minecraft/nbt/TagType$VariableSize<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] },
    record: &[],
};
