#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c333::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.init("org/apache/commons/lang3/ArrayUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c8::m48, &[Value::R(s1a.clone())]))?.r();
s1a = rt.check_cast(s1a.take(), "[Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;")?;
rt.put_field("org/apache/commons/lang3/text/translate/AggregateTranslator", "translators", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/AggregateTranslator", "translators", "[Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;", &s0a)?.r();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l6i;
s1i = l5i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = l4a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l7a.clone();
s1a = l1a.clone();
s2i = l2i;
s3a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/text/translate/CharSequenceTranslator", "translate", "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?.i();
l8i = s0i;
s0i = l8i;
if s0i == 0 { pc = 46; continue 'run; }
pc = 43; continue 'run;
}
43 => {
s0i = l8i;
return Ok(Value::I(s0i));
}
46 => {
l6i = l6i.wrapping_add(1i32);
pc = 14; continue 'run;
}
52 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/AggregateTranslator",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "translators", descriptor: "[Lorg/apache/commons/lang3/text/translate/CharSequenceTranslator;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
