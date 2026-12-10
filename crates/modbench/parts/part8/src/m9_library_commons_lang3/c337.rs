#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c333::m1, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashMap")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/apache/commons/lang3/text/translate/LookupTranslator", "lookupMap", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/HashSet")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/util/HashSet", "<init>", "()V", &[Value::R(s2a.clone())])?;
rt.put_field("org/apache/commons/lang3/text/translate/LookupTranslator", "prefixSet", &s0a, Value::R(s1a.clone()))?;
s0i = 2147483647i32;
l2i = s0i;
s0i = 0i32;
l3i = s0i;
s0a = l1a.clone();
if s0a.is_none() { pc = 142; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l1a.clone();
l4a = s0a.take();
s0a = l4a.clone();
s0i = rt.array_length(&s0a)?;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
pc = 46; continue 'run;
}
46 => {
s0i = l6i;
s1i = l5i;
if s0i >= s1i { pc = 142; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0a = l4a.clone();
s1i = l6i;
s0a = rt.array_load(&s0a, s1i)?.r();
l7a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "lookupMap", "Ljava/util/HashMap;", &s0a)?.r();
s1a = l7a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2a = l7a.clone();
s3i = 1i32;
s2a = rt.array_load(&s2a, s3i)?.r();
s2a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HashMap", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "prefixSet", "Ljava/util/HashSet;", &s0a)?.r();
s1a = l7a.clone();
s2i = 0i32;
s1a = rt.array_load(&s1a, s2i)?.r();
s2i = 0i32;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/HashSet", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
s0a = l7a.clone();
s1i = 0i32;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
l8i = s0i;
s0i = l8i;
s1i = l2i;
if s0i >= s1i { pc = 127; continue 'run; }
pc = 124; continue 'run;
}
124 => {
s0i = l8i;
l2i = s0i;
pc = 127; continue 'run;
}
127 => {
s0i = l8i;
s1i = l3i;
if s0i <= s1i { pc = 136; continue 'run; }
pc = 133; continue 'run;
}
133 => {
s0i = l8i;
l3i = s0i;
pc = 136; continue 'run;
}
136 => {
l6i = l6i.wrapping_add(1i32);
pc = 46; continue 'run;
}
142 => {
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/apache/commons/lang3/text/translate/LookupTranslator", "shortest", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l3i;
rt.put_field("org/apache/commons/lang3/text/translate/LookupTranslator", "longest", &s0a, Value::I(s1i))?;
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
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "prefixSet", "Ljava/util/HashSet;", &s0a)?.r();
s1a = l1a.clone();
s2i = l2i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1a = rt.invoke(Call::Static, "java/lang/Character", "valueOf", "(C)Ljava/lang/Character;", &[Value::I(s1i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/HashSet", "contains", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 116; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s0i = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "longest", "I", &s0a)?.i();
l4i = s0i;
s0i = l2i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "longest", "I", &s1a)?.i();
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 51; continue 'run; }
pc = 41; continue 'run;
}
41 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
pc = 51; continue 'run;
}
51 => {
s0i = l4i;
l5i = s0i;
pc = 55; continue 'run;
}
55 => {
s0i = l5i;
s1a = l0a.clone();
s1i = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "shortest", "I", &s1a)?.i();
if s0i < s1i { pc = 116; continue 'run; }
pc = 64; continue 'run;
}
64 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l2i;
s3i = l5i;
s2i = s2i.wrapping_add(s3i);
s0a = rt.invoke(Call::Interface, "java/lang/CharSequence", "subSequence", "(II)Ljava/lang/CharSequence;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l6a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("org/apache/commons/lang3/text/translate/LookupTranslator", "lookupMap", "Ljava/util/HashMap;", &s0a)?.r();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/util/HashMap", "get", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l7a = s0a.take();
s0a = l7a.clone();
if s0a.is_none() { pc = 110; continue 'run; }
pc = 101; continue 'run;
}
101 => {
s0a = l3a.clone();
s1a = l7a.clone();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0i = l5i;
return Ok(Value::I(s0i));
}
110 => {
l5i = l5i.wrapping_add(-1i32);
pc = 55; continue 'run;
}
116 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/LookupTranslator",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "([[Ljava/lang/CharSequence;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "lookupMap", descriptor: "Ljava/util/HashMap;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/HashMap<Ljava/lang/String;Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "prefixSet", descriptor: "Ljava/util/HashSet;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/util/HashSet<Ljava/lang/Character;>;"), annotations: &[] } }, FieldInfo { name: "shortest", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "longest", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
