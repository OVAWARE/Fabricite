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
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5a: Ref = None;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1i = l2i;
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 92i32;
if s0i != s1i { pc = 244; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0i = l2i;
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 244; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = l1a.clone();
s1i = l2i;
s2i = 1i32;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 117i32;
if s0i != s1i { pc = 244; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0i = 2i32;
l4i = s0i;
pc = 41; continue 'run;
}
41 => {
s0i = l2i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 75; continue 'run; }
pc = 54; continue 'run;
}
54 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 117i32;
if s0i != s1i { pc = 75; continue 'run; }
pc = 69; continue 'run;
}
69 => {
l4i = l4i.wrapping_add(1i32);
pc = 41; continue 'run;
}
75 => {
s0i = l2i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i >= s1i { pc = 106; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
s0i = rt.invoke(Call::Interface, "java/lang/CharSequence", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 43i32;
if s0i != s1i { pc = 106; continue 'run; }
pc = 103; continue 'run;
}
103 => {
l4i = l4i.wrapping_add(1i32);
pc = 106; continue 'run;
}
106 => {
s0i = l2i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1i = 4i32;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s1a.clone())])?.i();
if s0i > s1i { pc = 200; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l1a.clone();
s1i = l2i;
s2i = l4i;
s1i = s1i.wrapping_add(s2i);
s2i = l2i;
s3i = l4i;
s2i = s2i.wrapping_add(s3i);
s3i = 4i32;
s2i = s2i.wrapping_add(s3i);
s0a = rt.invoke(Call::Interface, "java/lang/CharSequence", "subSequence", "(II)Ljava/lang/CharSequence;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l5a = s0a.take();
s0a = l5a.clone();
s0a = match rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = 16i32;
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
l6i = s0i;
s0a = l3a.clone();
s1i = l6i;
s1i = (s1i as u16) as i32;
match rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 195; continue 'run;
}
163 => {
l6a = s0a.take();
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unable to parse unicode value: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l5a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = l6a.clone();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;Ljava/lang/Throwable;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
195 => {
s0i = l4i;
s1i = 4i32;
s0i = s0i.wrapping_add(s1i);
return Ok(Value::I(s0i));
}
200 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Less than 4 hex digits in unicode value: '"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s4i = l2i;
s5a = l1a.clone();
s5i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s5a.clone())])?.i();
s3a = rt.invoke(Call::Interface, "java/lang/CharSequence", "subSequence", "(II)Ljava/lang/CharSequence;", &[Value::R(s3a.clone()), Value::I(s4i), Value::I(s5i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("' due to end of CharSequence"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
244 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 163; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/text/translate/UnicodeUnescaper",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Ljava/lang/Deprecated;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] },
    record: &[],
};
