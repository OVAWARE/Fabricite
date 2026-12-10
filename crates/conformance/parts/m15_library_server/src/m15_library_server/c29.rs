#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1j = l1j;
rt.put_field("net/minecraft/nbt/NbtAccounter", "quota", &s0a, Value::J(s1j))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("net/minecraft/nbt/NbtAccounter", "maxDepth", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("net/minecraft/nbt/NbtAccounter")?;
s1a = s0a.clone(); 
s2j = 9223372036854775807i64;
s3i = 512i32;
rt.enter(crate::m15_library_server::c29::m0, &[Value::R(s1a.clone()), Value::J(s2j), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1j = l1j;
s2j = l3j;
s1j = s1j.wrapping_mul(s2j);
rt.invoke(Call::Virtual, "net/minecraft/nbt/NbtAccounter", "accountBytes", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2j: i64 = 0i64;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
let mut s4j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1j = args.get(1).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l1j;
s1j = 0i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 20; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2j = l1j;
s2a = rt.concat("Tried to account NBT tag with negative size: \u{1}", &[], &[(b'J', Value::J(s2j))])?;
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = l0a.clone();
s0j = rt.get_field("net/minecraft/nbt/NbtAccounter", "usage", "J", &s0a)?.j();
s1j = l1j;
s0j = s0j.wrapping_add(s1j);
s1a = l0a.clone();
s1j = rt.get_field("net/minecraft/nbt/NbtAccounter", "quota", "J", &s1a)?.j();
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 56; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = rt.new_object("net/minecraft/nbt/NbtAccounterException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2j = rt.get_field("net/minecraft/nbt/NbtAccounter", "usage", "J", &s2a)?.j();
s3j = l1j;
s4a = l0a.clone();
s4j = rt.get_field("net/minecraft/nbt/NbtAccounter", "quota", "J", &s4a)?.j();
s2a = rt.concat("Tried to read NBT tag that was too big; tried to allocate: \u{1} + \u{1} bytes where max allowed: \u{1}", &[], &[(b'J', Value::J(s2j)), (b'J', Value::J(s3j)), (b'J', Value::J(s4j))])?;
rt.enter(crate::m15_library_server::c30::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1j = rt.get_field("net/minecraft/nbt/NbtAccounter", "usage", "J", &s1a)?.j();
s2j = l1j;
s1j = s1j.wrapping_add(s2j);
rt.put_field("net/minecraft/nbt/NbtAccounter", "usage", &s0a, Value::J(s1j))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/nbt/NbtAccounter", "depth", "I", &s0a)?.i();
s1a = l0a.clone();
s1i = rt.get_field("net/minecraft/nbt/NbtAccounter", "maxDepth", "I", &s1a)?.i();
if s0i < s1i { pc = 28; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = rt.new_object("net/minecraft/nbt/NbtAccounterException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2i = rt.get_field("net/minecraft/nbt/NbtAccounter", "maxDepth", "I", &s2a)?.i();
s2a = rt.concat("Tried to read NBT tag with too high complexity, depth > \u{1}", &[], &[(b'I', Value::I(s2i))])?;
rt.enter(crate::m15_library_server::c30::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
28 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("net/minecraft/nbt/NbtAccounter", "depth", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
rt.put_field("net/minecraft/nbt/NbtAccounter", "depth", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("net/minecraft/nbt/NbtAccounter", "depth", "I", &s0a)?.i();
if s0i > 0 { pc = 17; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = rt.new_object("net/minecraft/nbt/NbtAccounterException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NBT-Accounter tried to pop stack-depth at top-level"));
rt.enter(crate::m15_library_server::c30::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
17 => {
s0a = l0a.clone();
s1a = s0a.clone(); 
s1i = rt.get_field("net/minecraft/nbt/NbtAccounter", "depth", "I", &s1a)?.i();
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
rt.put_field("net/minecraft/nbt/NbtAccounter", "depth", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/NbtAccounter",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(JI)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "create", descriptor: "(J)Lnet/minecraft/nbt/NbtAccounter;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "defaultQuota", descriptor: "()Lnet/minecraft/nbt/NbtAccounter;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uncompressedQuota", descriptor: "()Lnet/minecraft/nbt/NbtAccounter;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unlimitedHeap", descriptor: "()Lnet/minecraft/nbt/NbtAccounter;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accountBytes", descriptor: "(JJ)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accountBytes", descriptor: "(J)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pushDepth", descriptor: "()V", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "popDepth", descriptor: "()V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUsage", descriptor: "()J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDepth", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEFAULT_NBT_QUOTA", descriptor: "I", is_static: true, constant: Some(Constant::Int(2097152)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "UNCOMPRESSED_NBT_QUOTA", descriptor: "I", is_static: true, constant: Some(Constant::Int(104857600)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_STACK_DEPTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(512)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "quota", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "usage", descriptor: "J", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "maxDepth", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "depth", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
