#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntComparators$OppositeComparator"));
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/ints/IntComparators$OppositeComparator")?;
s0a = rt.get_field("it/unimi/dsi/fastutil/ints/IntComparators$OppositeComparator", "comparator", "Lit/unimi/dsi/fastutil/ints/IntComparator;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
15 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntComparators$OppositeComparator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c7366::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_none() { pc = 11; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/ints/IntComparator"));
if s0i == 0 { pc = 16; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/ints/IntComparator")?;
return Ok(Value::R(s0a.clone()));
}
16 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntComparators$1")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c7364::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntComparators$NaturalImplicitComparator")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c7365::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/ints/IntComparators", "NATURAL_COMPARATOR", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntComparators$OppositeImplicitComparator")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c7367::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/ints/IntComparators", "OPPOSITE_COMPARATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/IntComparators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "oppositeComparator", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntComparator;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asIntComparator", descriptor: "(Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Comparator<-Ljava/lang/Integer;>;)Lit/unimi/dsi/fastutil/ints/IntComparator;"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "NATURAL_COMPARATOR", descriptor: "Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "OPPOSITE_COMPARATOR", descriptor: "Lit/unimi/dsi/fastutil/ints/IntComparator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
