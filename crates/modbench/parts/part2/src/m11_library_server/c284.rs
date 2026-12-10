#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("net/minecraft/nbt/ListTag")?;
s2a = s1a.clone(); 
rt.enter(crate::m11_library_server::c272::m0, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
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
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("net/minecraft/nbt/ListTag")?;
s2a = s1a.clone(); 
rt.enter(crate::m11_library_server::c272::m0, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s1a = rt.new_object("net/minecraft/nbt/ListTag")?;
s2a = s1a.clone(); 
rt.enter(crate::m11_library_server::c272::m0, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/ints/IntConsumer", "accept", "(I)V", Target::Outside { call: Call::Virtual, owner: "net/minecraft/nbt/NbtOps$GenericListCollector", name: "lambda$new$0", descriptor: "(I)V" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/ints/IntArrayList", "forEach", "(Lit/unimi/dsi/fastutil/ints/IntConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s1a = rt.new_object("net/minecraft/nbt/ListTag")?;
s2a = s1a.clone(); 
rt.enter(crate::m11_library_server::c272::m0, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/bytes/ByteConsumer", "accept", "(B)V", Target::Outside { call: Call::Virtual, owner: "net/minecraft/nbt/NbtOps$GenericListCollector", name: "lambda$new$1", descriptor: "(B)V" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/bytes/ByteArrayList", "forEach", "(Lit/unimi/dsi/fastutil/bytes/ByteConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
s1a = rt.new_object("net/minecraft/nbt/ListTag")?;
s2a = s1a.clone(); 
rt.enter(crate::m11_library_server::c272::m0, &[Value::R(s2a.clone())])?;
rt.put_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", &s0a, Value::R(s1a.clone()))?;
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.make_lambda("it/unimi/dsi/fastutil/longs/LongConsumer", "accept", "(J)V", Target::Outside { call: Call::Virtual, owner: "net/minecraft/nbt/NbtOps$GenericListCollector", name: "lambda$new$2", descriptor: "(J)V" }, vec![Value::R(s1a.clone())]);
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/longs/LongArrayList", "forEach", "(Lit/unimi/dsi/fastutil/longs/LongConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
s1j = l1j;
s1a = rt.init("net/minecraft/nbt/LongTag").and_then(|()| rt.enter(crate::m11_library_server::c277::m1, &[Value::J(s1j)]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
s1i = l1i;
s1a = rt.init("net/minecraft/nbt/ByteTag").and_then(|()| rt.enter(crate::m11_library_server::c253::m1, &[Value::I(s1i)]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("net/minecraft/nbt/NbtOps$GenericListCollector", "result", "Lnet/minecraft/nbt/ListTag;", &s0a)?.r();
s1i = l1i;
s1a = rt.init("net/minecraft/nbt/IntTag").and_then(|()| rt.enter(crate::m11_library_server::c269::m1, &[Value::I(s1i)]))?.r();
s0i = rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/NbtOps$GenericListCollector",
    super_name: "java/lang/Object",
    interfaces: &["net/minecraft/nbt/NbtOps$ListCollector"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lnet/minecraft/nbt/ListTag;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntArrayList;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteArrayList;)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/longs/LongArrayList;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/NbtOps$ListCollector;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "result", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$2", descriptor: "(J)V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$1", descriptor: "(B)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$new$0", descriptor: "(I)V", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "result", descriptor: "Lnet/minecraft/nbt/ListTag;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
