#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
s2i = l2i;
rt.enter(calcite_modkit::linked!("m3_library_guava_33_6_0_jre::c290::m2"), &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/collect/Iterators$ArrayItr", "array", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/collect/Iterators$ArrayItr", "array", "[Ljava/lang/Object;", &s0a)?.r();
s1i = l1i;
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/Iterators$ArrayItr")?;
s1a = s0a.clone(); 
s2i = 0i32;
s2a = rt.new_ref_array("java/lang/Object", s2i)?;
s3i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c672::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/common/collect/Iterators$ArrayItr", "EMPTY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Iterators$ArrayItr",
    super_name: "com/google/common/collect/AbstractIndexedListIterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Ljava/lang/Object;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("([TT;I)V"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: Some("(I)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY", descriptor: "Lcom/google/common/collect/UnmodifiableListIterator;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lcom/google/common/collect/UnmodifiableListIterator<Ljava/lang/Object;>;"), annotations: &[] } }, FieldInfo { name: "array", descriptor: "[Ljava/lang/Object;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("[TT;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<T:Ljava/lang/Object;>Lcom/google/common/collect/AbstractIndexedListIterator<TT;>;"), annotations: &[] },
    record: &[],
};
