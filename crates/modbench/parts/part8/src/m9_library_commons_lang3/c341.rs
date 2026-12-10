#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c333::m1, &[Value::R(s0a.clone())])?;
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
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = 48i32;
if s0i < s1i { pc = 16; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = l1i;
s1i = 51i32;
if s0i > s1i { pc = 16; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = 1i32;
pc = 17; continue 'run;
}
16 => {
s0i = 0i32;
pc = 17; continue 'run;
}
17 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
l4i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 92i32;
if s0i != s1i { pc = 187; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0i = l4i;
if s0i <= 0 { pc = 187; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("org/apache/commons/lang3/CharUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c19::m10, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 187; continue 'run; }
pc = 53; continue 'run;
}
53 => {
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l6i = s0i;
s0i = l2i;
s1i = 2i32;
s0i = s0i.wrapping_add(s1i);
l7i = s0i;
s0i = l2i;
s1i = 3i32;
s0i = s0i.wrapping_add(s1i);
l8i = s0i;
s0a = l5a.clone();
s1a = l1a.clone();
s2i = l6i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = l4i;
s1i = 1i32;
if s0i <= s1i { pc = 165; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l1a.clone();
s1i = l7i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("org/apache/commons/lang3/CharUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c19::m10, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 165; continue 'run; }
pc = 102; continue 'run;
}
102 => {
s0a = l5a.clone();
s1a = l1a.clone();
s2i = l7i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = l4i;
s1i = 2i32;
if s0i <= s1i { pc = 165; continue 'run; }
pc = 122; continue 'run;
}
122 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l6i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0i = rt.enter(crate::m9_library_commons_lang3::c341::m1, &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
if s0i == 0 { pc = 165; continue 'run; }
pc = 137; continue 'run;
}
137 => {
s0a = l1a.clone();
s1i = l8i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0i = rt.init("org/apache/commons/lang3/CharUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c19::m10, &[Value::I(s0i)]))?.i();
if s0i == 0 { pc = 165; continue 'run; }
pc = 151; continue 'run;
}
151 => {
s0a = l5a.clone();
s1a = l1a.clone();
s2i = l8i;
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 165; continue 'run;
}
165 => {
s0a = l3a.clone();
s1a = l5a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s2i = 8i32;
s1i = rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0i = 1i32;
s1a = l5a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
187 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/OctalUnescaper",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isZeroToThree", descriptor: "(C)Z", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
