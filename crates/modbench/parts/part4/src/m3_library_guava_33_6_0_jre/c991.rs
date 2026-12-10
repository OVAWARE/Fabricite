#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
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
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 3i32;
s0a = rt.new_ref_array("com/google/common/collect/SortedLists$KeyAbsentBehavior", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_LOWER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_HIGHER", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "INVERTED_INSERTION_INDEX", "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c991::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/collect/SortedLists$KeyAbsentBehavior$1")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NEXT_LOWER"));
s3i = 0i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c988::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_LOWER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/collect/SortedLists$KeyAbsentBehavior$2")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NEXT_HIGHER"));
s3i = 1i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c989::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "NEXT_HIGHER", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/common/collect/SortedLists$KeyAbsentBehavior$3")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("INVERTED_INSERTION_INDEX"));
s3i = 2i32;
rt.enter(crate::m3_library_guava_33_6_0_jre::c990::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "INVERTED_INSERTION_INDEX", Value::R(s0a.clone()))?;
s0a = rt.init("com/google/common/collect/SortedLists$KeyAbsentBehavior").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c991::m4, &[]))?.r();
rt.put_static("com/google/common/collect/SortedLists$KeyAbsentBehavior", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/SortedLists$KeyAbsentBehavior",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "resultIndex", descriptor: "(I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x400, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "$values", descriptor: "()[Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;ILcom/google/common/collect/SortedLists$1;)V", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NEXT_LOWER", descriptor: "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NEXT_HIGHER", descriptor: "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "INVERTED_INSERTION_INDEX", descriptor: "Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4420, signature: Some("Ljava/lang/Enum<Lcom/google/common/collect/SortedLists$KeyAbsentBehavior;>;"), annotations: &[] },
    record: &[],
};
