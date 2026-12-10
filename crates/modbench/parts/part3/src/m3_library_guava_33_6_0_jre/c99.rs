#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s0a.clone())]))?.r();
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "toString", "(Ljava/lang/Object;)Ljava/lang/CharSequence;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 31; continue 'run;
}
31 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("com/google/common/base/Joiner", "separator", "Ljava/lang/String;", &s1a)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l1a.clone();
s1a = l0a.clone();
s2a = l2a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "toString", "(Ljava/lang/Object;)Ljava/lang/CharSequence;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/lang/Appendable", "append", "(Ljava/lang/CharSequence;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 31; continue 'run;
}
71 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s0a = match rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "appendTo", "(Ljava/lang/Appendable;Ljava/util/Iterator;)Ljava/lang/Appendable;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
pc = 20; continue 'run;
}
10 => {
l3a = s0a.take();
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "(Ljava/lang/Object;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
20 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/io/IOException") { s0a = Some(thrown.0); pc = 10; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/List"));
if s0i == 0 { pc = 125; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
if s0i != 0 { pc = 24; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = Some(rt.intern(""));
return Ok(Value::R(s0a.clone()));
}
24 => {
s0i = l2i;
s0a = rt.new_ref_array("java/lang/CharSequence", s0i)?;
l3a = s0a.take();
s0i = 0i32;
l4i = s0i;
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 40; continue 'run;
}
40 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 99; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
s0i = l4i;
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
if s0i != s1i { pc = 83; continue 'run; }
pc = 66; continue 'run;
}
66 => {
s0a = l3a.clone();
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
s2a = l3a.clone();
s2i = rt.array_length(&s2a)?;
s3i = 1i32;
s2i = s2i.wrapping_add(s3i);
s1i = rt.init("com/google/common/base/Joiner").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c99::m22, &[Value::I(s1i), Value::I(s2i)]))?.i();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/CharSequence;")?;
l3a = s0a.take();
pc = 83; continue 'run;
}
83 => {
s0a = l3a.clone();
s1i = l4i;
l4i = l4i.wrapping_add(1i32);
s2a = l0a.clone();
s3a = l6a.clone();
s2a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "toString", "(Ljava/lang/Object;)Ljava/lang/CharSequence;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 40; continue 'run;
}
99 => {
s0i = l4i;
s1a = l3a.clone();
s1i = rt.array_length(&s1a)?;
if s0i == s1i { pc = 116; continue 'run; }
pc = 106; continue 'run;
}
106 => {
s0a = l3a.clone();
s1i = l4i;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOf", "([Ljava/lang/Object;I)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/CharSequence;")?;
l3a = s0a.take();
pc = 116; continue 'run;
}
116 => {
s0a = l0a.clone();
s0a = rt.get_field("com/google/common/base/Joiner", "separator", "Ljava/lang/String;", &s0a)?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Static, "java/lang/String", "join", "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
125 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/Iterable", "iterator", "()Ljava/util/Iterator;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "join", "(Ljava/util/Iterator;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.new_object("java/lang/StringBuilder")?;
s2a = s1a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s2a.clone())])?;
s2a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/base/Joiner", "appendTo", "(Ljava/lang/StringBuilder;Ljava/util/Iterator;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Static, "java/util/Objects", "requireNonNull", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/CharSequence")?;
pc = 23; continue 'run;
}
19 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 23; continue 'run;
}
23 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0i: i32 = 0i32;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0i = args.get(0).map_or(0i32, |value| value.i());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("cannot store more than Integer.MAX_VALUE elements"));
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0i = l1i;
s1i = l0i;
if s0i > s1i { pc = 21; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0i = l0i;
return Ok(Value::I(s0i));
}
21 => {
s0i = l0i;
s1i = l0i;
s2i = 1i32;
s1i = s1i.wrapping_shr(s2i as u32);
s0i = s0i.wrapping_add(s1i);
s1i = 1i32;
s0i = s0i.wrapping_add(s1i);
l2i = s0i;
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 43; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l1i;
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
s0i = rt.invoke(Call::Static, "java/lang/Integer", "highestOneBit", "(I)I", &[Value::I(s0i)])?.i();
s1i = 1i32;
s0i = s0i.wrapping_shl(s1i as u32);
l2i = s0i;
pc = 43; continue 'run;
}
43 => {
s0i = l2i;
if s0i >= 0 { pc = 50; continue 'run; }
pc = 47; continue 'run;
}
47 => {
s0i = 2147483647i32;
l2i = s0i;
pc = 50; continue 'run;
}
50 => {
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/base/Joiner",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "on", descriptor: "(Ljava/lang/String;)Lcom/google/common/base/Joiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "on", descriptor: "(C)Lcom/google/common/base/Joiner;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/base/Joiner;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/Appendable;Ljava/lang/Iterable;)Ljava/lang/Appendable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/Appendable;>(TA;Ljava/lang/Iterable<*>;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/Appendable;Ljava/util/Iterator;)Ljava/lang/Appendable;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("<A::Ljava/lang/Appendable;>(TA;Ljava/util/Iterator<*>;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/Appendable;[Ljava/lang/Object;)Ljava/lang/Appendable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("<A::Ljava/lang/Appendable;>(TA;[Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/Appendable;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Appendable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x91, signature: Some("<A::Ljava/lang/Appendable;>(TA;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)TA;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/Iterable;)Ljava/lang/StringBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/StringBuilder;Ljava/lang/Iterable<*>;)Ljava/lang/StringBuilder;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/StringBuilder;Ljava/util/Iterator;)Ljava/lang/StringBuilder;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/lang/StringBuilder;Ljava/util/Iterator<*>;)Ljava/lang/StringBuilder;"), annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/StringBuilder;[Ljava/lang/Object;)Ljava/lang/StringBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendTo", descriptor: "(Ljava/lang/StringBuilder;Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/StringBuilder;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x91, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Iterable<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/util/Iterator;)Ljava/lang/String;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: Some("(Ljava/util/Iterator<*>;)Ljava/lang/String;"), annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "([Ljava/lang/Object;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "join", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x91, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "useForNull", descriptor: "(Ljava/lang/String;)Lcom/google/common/base/Joiner;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipNulls", descriptor: "()Lcom/google/common/base/Joiner;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withKeyValueSeparator", descriptor: "(C)Lcom/google/common/base/Joiner$MapJoiner;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withKeyValueSeparator", descriptor: "(Ljava/lang/String;)Lcom/google/common/base/Joiner$MapJoiner;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "(Ljava/lang/Object;)Ljava/lang/CharSequence;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterable", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("(Ljava/lang/Object;Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Iterable<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "expandedCapacity", descriptor: "(II)I", is_static: true, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/google/common/base/Joiner;Lcom/google/common/base/Joiner$1;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "(Lcom/google/common/base/Joiner;)Ljava/lang/String;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "separator", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
