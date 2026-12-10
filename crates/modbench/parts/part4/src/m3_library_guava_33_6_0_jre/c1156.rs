#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/google/common/escape/Escapers$Builder$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
s2i = l3i;
s3i = l4i;
rt.enter(crate::m3_library_guava_33_6_0_jre::c1148::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?;
s0a = l0a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/escape/Escapers$Builder$1", "this$0", "Lcom/google/common/escape/Escapers$Builder;", &s1a)?.r();
s1a = rt.init("com/google/common/escape/Escapers$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1157::m6, &[Value::R(s1a.clone())]))?.r();
if s1a.is_none() { pc = 37; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/escape/Escapers$Builder$1", "this$0", "Lcom/google/common/escape/Escapers$Builder;", &s1a)?.r();
s1a = rt.init("com/google/common/escape/Escapers$Builder").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c1157::m6, &[Value::R(s1a.clone())]))?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/String", "toCharArray", "()[C", &[Value::R(s1a.clone())])?.r();
pc = 38; continue 'run;
}
37 => {
s1a = None;
pc = 38; continue 'run;
}
38 => {
rt.put_field("com/google/common/escape/Escapers$Builder$1", "replacementChars", &s0a, Value::R(s1a.clone()))?;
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
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/escape/Escapers$Builder$1", "replacementChars", "[C", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/escape/Escapers$Builder$1",
    super_name: "com/google/common/escape/ArrayBasedCharEscaper",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/escape/Escapers$Builder;Ljava/util/Map;CC)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "escapeUnsafe", descriptor: "(C)[C", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "replacementChars", descriptor: "[C", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lcom/google/common/escape/Escapers$Builder;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
