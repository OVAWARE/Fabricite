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
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
let mut s4j: i64 = 0i64;
let mut s5i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1153i32;
s0a = rt.new_ref_array("net/minecraft/nbt/LongTag", s0i)?;
rt.put_static("net/minecraft/nbt/LongTag$Cache", "cache", Value::R(s0a.clone()))?;
s0i = 0i32;
l0i = s0i;
pc = 11; continue 'run;
}
11 => {
s0i = l0i;
s1a = rt.get_static("net/minecraft/nbt/LongTag$Cache", "cache", "[Lnet/minecraft/nbt/LongTag;")?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 42; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = rt.get_static("net/minecraft/nbt/LongTag$Cache", "cache", "[Lnet/minecraft/nbt/LongTag;")?.r();
s1i = l0i;
s2a = rt.new_object("net/minecraft/nbt/LongTag")?;
s3a = s2a.clone(); 
s4i = -128i32;
s5i = l0i;
s4i = s4i.wrapping_add(s5i);
s4j = s4i as i64;
rt.enter(crate::m11_library_server::c277::m0, &[Value::R(s3a.clone()), Value::J(s4j)])?;
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
l0i = l0i.wrapping_add(1i32);
pc = 11; continue 'run;
}
42 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/LongTag$Cache",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "HIGH", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "LOW", descriptor: "I", is_static: true, constant: Some(Constant::Int(-128)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "cache", descriptor: "[Lnet/minecraft/nbt/LongTag;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
