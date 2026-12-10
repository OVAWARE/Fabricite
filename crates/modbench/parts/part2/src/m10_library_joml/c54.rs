#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("org/joml/Options", "useNumberFormat", "Z")?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0i = rt.get_static("org/joml/Options", "numberFormatDecimals", "I")?.i();
s0a = rt.new_array(b'C', s0i)?;
l1a = s0a.take();
s0a = l1a.clone();
s1i = 48i32;
rt.invoke(Call::Static, "java/util/Arrays", "fill", "([CC)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.new_object("java/text/DecimalFormat")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuffer")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuffer", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern(" 0."));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = rt.new_object("java/lang/String")?;
s4a = s3a.clone(); 
s5a = l1a.clone();
rt.invoke(Call::Special, "java/lang/String", "<init>", "([C)V", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern("E0;-"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "append", "(Ljava/lang/String;)Ljava/lang/StringBuffer;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuffer", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/text/DecimalFormat", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l0a = s0a.take();
pc = 72; continue 'run;
}
60 => {
s0a = rt.get_static("java/util/Locale", "ENGLISH", "Ljava/util/Locale;")?.r();
s0a = rt.invoke(Call::Static, "java/text/NumberFormat", "getNumberInstance", "(Ljava/util/Locale;)Ljava/text/NumberFormat;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
rt.invoke(Call::Virtual, "java/text/NumberFormat", "setGroupingUsed", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 72; continue 'run;
}
72 => {
s0a = l0a.clone();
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
if s0a.is_some() { pc = 6; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
6 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "trim", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 18; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
18 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Ljava/lang/String;)Ljava/lang/Boolean;", &[Value::R(s0a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s0a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("joml.debug"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "DEBUG", Value::I(s0i))?;
s0a = Some(rt.intern("joml.nounsafe"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "NO_UNSAFE", Value::I(s0i))?;
s0a = Some(rt.intern("joml.internalunsafe"));
s1a = Some(rt.intern("true"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "INTERNAL_UNSAFE", Value::I(s0i))?;
s0a = Some(rt.intern("joml.forceUnsafe"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "FORCE_UNSAFE", Value::I(s0i))?;
s0a = Some(rt.intern("joml.fastmath"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "FASTMATH", Value::I(s0i))?;
s0a = Some(rt.intern("joml.sinLookup"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "SIN_LOOKUP", Value::I(s0i))?;
s0a = Some(rt.intern("joml.sinLookup.bits"));
s1a = Some(rt.intern("14"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())])?.i();
rt.put_static("org/joml/Options", "SIN_LOOKUP_BITS", Value::I(s0i))?;
s0a = Some(rt.intern("joml.format"));
s1a = Some(rt.intern("true"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "useNumberFormat", Value::I(s0i))?;
s0a = Some(rt.intern("joml.useMathFma"));
s1a = Some(rt.intern("false"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m2, &[Value::R(s0a.clone())]))?.i();
rt.put_static("org/joml/Options", "USE_MATH_FMA", Value::I(s0i))?;
s0a = Some(rt.intern("joml.format.decimals"));
s1a = Some(rt.intern("3"));
s0a = rt.invoke(Call::Static, "java/lang/System", "getProperty", "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;)I", &[Value::R(s0a.clone())])?.i();
rt.put_static("org/joml/Options", "numberFormatDecimals", Value::I(s0i))?;
s0a = rt.init("org/joml/Options").and_then(|()| rt.enter(crate::m10_library_joml::c54::m1, &[]))?.r();
rt.put_static("org/joml/Options", "NUMBER_FORMAT", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/joml/Options",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "decimalFormat", descriptor: "()Ljava/text/NumberFormat;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hasOption", descriptor: "(Ljava/lang/String;)Z", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "DEBUG", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NO_UNSAFE", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "INTERNAL_UNSAFE", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "FORCE_UNSAFE", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "FASTMATH", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SIN_LOOKUP", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SIN_LOOKUP_BITS", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "useNumberFormat", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "USE_MATH_FMA", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "numberFormatDecimals", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "NUMBER_FORMAT", descriptor: "Ljava/text/NumberFormat;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
