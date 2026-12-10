#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 16; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
if s0a.is_some() { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 21; continue 'run;
}
12 => {
s0i = 0i32;
pc = 21; continue 'run;
}
16 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 21; continue 'run;
}
21 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l1i;
rt.put_field("org/apache/commons/lang3/Strings", "ignoreCase", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("org/apache/commons/lang3/Strings", "nullIsLess", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4i = -1i32;
s0a = rt.invoke(Call::Virtual, "org/apache/commons/lang3/Strings", "replace", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::I(s4i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5i: i32 = 0i32;
let mut l6i: i32 = 0i32;
let mut l7i: i32 = 0i32;
let mut l8i: i32 = 0i32;
let mut l9a: Ref = None;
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
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.init("org/apache/commons/lang3/StringUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c65::m84, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l2a.clone();
s0i = rt.init("org/apache/commons/lang3/StringUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c65::m84, &[Value::R(s0a.clone())]))?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 23; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0i = l4i;
if s0i != 0 { pc = 25; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
25 => {
s0a = l0a.clone();
s0i = rt.get_field("org/apache/commons/lang3/Strings", "ignoreCase", "Z", &s0a)?.i();
if s0i == 0 { pc = 37; continue 'run; }
pc = 32; continue 'run;
}
32 => {
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "toLowerCase", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
pc = 37; continue 'run;
}
37 => {
s0i = 0i32;
l5i = s0i;
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = l5i;
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/Strings", "indexOf", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
l6i = s0i;
s0i = l6i;
s1i = -1i32;
if s0i != s1i { pc = 58; continue 'run; }
pc = 56; continue 'run;
}
56 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
58 => {
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l7i;
s0i = s0i.wrapping_sub(s1i);
s1i = 0i32;
s0i = rt.invoke(Call::Static, "java/lang/Math", "max", "(II)I", &[Value::I(s0i), Value::I(s1i)])?.i();
l8i = s0i;
s0i = l8i;
s1i = l4i;
if s1i >= 0 { pc = 89; continue 'run; }
pc = 84; continue 'run;
}
84 => {
s1i = 16i32;
pc = 96; continue 'run;
}
89 => {
s1i = l4i;
s2i = 64i32;
s1i = rt.invoke(Call::Static, "java/lang/Math", "min", "(II)I", &[Value::I(s1i), Value::I(s2i)])?.i();
pc = 96; continue 'run;
}
96 => {
s0i = s0i.wrapping_mul(s1i);
l8i = s0i;
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3i = l8i;
s2i = s2i.wrapping_add(s3i);
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l9a = s0a.take();
pc = 115; continue 'run;
}
115 => {
s0i = l6i;
s1i = -1i32;
if s0i == s1i { pc = 167; continue 'run; }
pc = 121; continue 'run;
}
121 => {
s0a = l9a.clone();
s1a = l1a.clone();
s2i = l5i;
s3i = l6i;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = l6i;
s1i = l7i;
s0i = s0i.wrapping_add(s1i);
l5i = s0i;
l4i = l4i.wrapping_add(-1i32);
s0i = l4i;
if s0i != 0 { pc = 154; continue 'run; }
pc = 151; continue 'run;
}
151 => {
pc = 167; continue 'run;
}
154 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3i = l5i;
s0i = rt.invoke(Call::Virtual, "org/apache/commons/lang3/Strings", "indexOf", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?.i();
l6i = s0i;
pc = 115; continue 'run;
}
167 => {
s0a = l9a.clone();
s1a = l1a.clone();
s2i = l5i;
s3a = l1a.clone();
s3i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s3a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/CharSequence;II)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0a = l9a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m28(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.enter(crate::m9_library_commons_lang3::c70::m3, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m29(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.init("org/apache/commons/lang3/Strings").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c70::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m30(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("org/apache/commons/lang3/Strings$CiStrings")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = None;
rt.enter(crate::m9_library_commons_lang3::c68::m7, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
rt.put_static("org/apache/commons/lang3/Strings", "CI", Value::R(s0a.clone()))?;
s0a = rt.new_object("org/apache/commons/lang3/Strings$CsStrings")?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = None;
rt.enter(crate::m9_library_commons_lang3::c69::m7, &[Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
rt.put_static("org/apache/commons/lang3/Strings", "CS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/Strings",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "builder", descriptor: "()Lorg/apache/commons/lang3/Strings$Builder;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x19, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "(Lorg/apache/commons/lang3/function/ToBooleanBiFunction;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8a, signature: Some("(Lorg/apache/commons/lang3/function/ToBooleanBiFunction<Ljava/lang/CharSequence;Ljava/lang/CharSequence;>;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "eq", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ZZ)V", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "appendIfMissing", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "compare", descriptor: "(Ljava/lang/String;Ljava/lang/String;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "contains", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "containsAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endsWith", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "endsWithAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equalsAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isCaseSensitive", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isNullIsLess", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lastIndexOf", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "prependIfMissing", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "remove", descriptor: "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeEnd", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeStart", descriptor: "(Ljava/lang/String;Ljava/lang/CharSequence;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replace", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "replaceOnce", descriptor: "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startsWith", descriptor: "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "startsWithAny", descriptor: "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x81, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ZZLorg/apache/commons/lang3/Strings$1;)V", is_static: false, code: Some(m28 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Z", is_static: true, code: Some(m29 as MethodFn), subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m30 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CI", descriptor: "Lorg/apache/commons/lang3/Strings;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "CS", descriptor: "Lorg/apache/commons/lang3/Strings;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ignoreCase", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "nullIsLess", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: None, annotations: &[] },
    record: &[],
};
