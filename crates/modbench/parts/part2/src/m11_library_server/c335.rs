#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l0i;
if s0i < 0 { pc = 12; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = l0i;
s1a = rt.get_static("net/minecraft/nbt/TagTypes", "TYPES", "[Lnet/minecraft/nbt/TagType;")?.r();
s1i = rt.array_length(&s1a)?;
if s0i < s1i { pc = 17; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l0i;
s0a = rt.init("net/minecraft/nbt/TagType").and_then(|()| rt.enter(crate::m11_library_server::c334::m7, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = rt.get_static("net/minecraft/nbt/TagTypes", "TYPES", "[Lnet/minecraft/nbt/TagType;")?.r();
s1i = l0i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 13i32;
s0a = rt.new_ref_array("net/minecraft/nbt/TagType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("net/minecraft/nbt/EndTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("net/minecraft/nbt/ByteTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("net/minecraft/nbt/ShortTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("net/minecraft/nbt/IntTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("net/minecraft/nbt/LongTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("net/minecraft/nbt/FloatTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("net/minecraft/nbt/DoubleTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = rt.get_static("net/minecraft/nbt/ByteArrayTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3a = rt.get_static("net/minecraft/nbt/StringTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3a = rt.get_static("net/minecraft/nbt/ListTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3a = rt.get_static("net/minecraft/nbt/CompoundTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3a = rt.get_static("net/minecraft/nbt/IntArrayTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3a = rt.get_static("net/minecraft/nbt/LongArrayTag", "TYPE", "Lnet/minecraft/nbt/TagType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("net/minecraft/nbt/TagTypes", "TYPES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/TagTypes",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "(I)Lnet/minecraft/nbt/TagType;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(I)Lnet/minecraft/nbt/TagType<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "TYPES", descriptor: "[Lnet/minecraft/nbt/TagType;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: Some("[Lnet/minecraft/nbt/TagType<*>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
