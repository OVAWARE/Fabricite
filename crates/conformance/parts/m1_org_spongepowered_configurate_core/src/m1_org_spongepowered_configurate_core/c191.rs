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
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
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
s3a = None;
rt.enter(crate::m1_org_spongepowered_configurate_core::c194::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::R(s3a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("org/spongepowered/configurate/util/NamingSchemes").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c194::m5, &[]))?.r();
s1a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Pattern", "matcher", "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "find", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 17; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
17 => {
s0a = rt.new_object("java/lang/StringBuffer")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l3a = s0a.take();
pc = 29; continue 'run;
}
29 => {
s0a = l2a.clone();
s1a = l3a.clone();
s2a = Some(rt.intern(""));
s0a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "appendReplacement", "(Ljava/lang/StringBuffer;Ljava/lang/String;)Ljava/util/regex/Matcher;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "start", "()I", &[Value::R(s2a.clone())])?.i();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "codePointAt", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "appendCodePoint", "(I)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l3a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s2i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "end", "()I", &[Value::R(s2a.clone())])?.i();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "codePointBefore", "(I)I", &[Value::R(s1a.clone()), Value::I(s2i)])?.i();
s1i = rt.invoke(Call::Static, "java/lang/Character", "toUpperCase", "(I)I", &[Value::I(s1i)])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "appendCodePoint", "(I)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l2a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "find", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 29; continue 'run; }
pc = 73; continue 'run;
}
73 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/regex/Matcher", "appendTail", "(Ljava/lang/StringBuffer;)Ljava/lang/StringBuffer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l3a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/util/NamingSchemes$2",
    super_name: "org/spongepowered/configurate/util/NamingSchemes",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "coerce", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: None, annotations: &[] },
    record: &[],
};
