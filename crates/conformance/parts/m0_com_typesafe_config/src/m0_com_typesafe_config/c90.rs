#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c50::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("com/typesafe/config/impl/ConfigNumber", "originalText", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/ConfigNumber", "originalText", "Ljava/lang/String;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s6j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l2j = s0j;
s0j = l2j;
s1j = -2147483648i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 21; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0j = l2j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i <= 0 { pc = 55; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$WrongType")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l1a.clone();
s4a = Some(rt.intern("32-bit integer"));
s5a = rt.new_object("java/lang/StringBuilder")?;
s6a = s5a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s6a.clone())])?;
s6a = Some(rt.intern("out-of-range value "));
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
s6j = l2j;
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s5a.clone()), Value::J(s6j)])?.r();
s5a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s5a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c15::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
55 => {
s0j = l2j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s0d = s0j as f64;
s1a = l0a.clone();
s1d = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "doubleValue", "()D", &[Value::R(s1a.clone())])?.d();
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i != 0 { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = 1i32;
pc = 20; continue 'run;
}
19 => {
s0i = 0i32;
pc = 20; continue 'run;
}
20 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNumber"));
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/ConfigNumber"));
if s0i == 0 { pc = 77; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "canEqual", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 77; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/ConfigNumber")?;
l2a = s0a.take();
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c90::m6, &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 52; continue 'run; }
pc = 27; continue 'run;
}
27 => {
s0a = l2a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c90::m6, &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s1a = l2a.clone();
s1j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
s0i = s0j.cmp(&s1j) as i32;
if s0i != 0 { pc = 50; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = 1i32;
pc = 51; continue 'run;
}
50 => {
s0i = 0i32;
pc = 51; continue 'run;
}
51 => {
return Ok(Value::I(s0i));
}
52 => {
s0a = l2a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c90::m6, &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 75; continue 'run; }
pc = 59; continue 'run;
}
59 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s1a = l2a.clone();
s1d = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "doubleValue", "()D", &[Value::R(s1a.clone())])?.d();
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i != 0 { pc = 75; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0i = 1i32;
pc = 76; continue 'run;
}
75 => {
s0i = 0i32;
pc = 76; continue 'run;
}
76 => {
return Ok(Value::I(s0i));
}
77 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1j: i64 = 0i64;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.enter(crate::m0_com_typesafe_config::c90::m6, &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 15; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
pc = 23; continue 'run;
}
15 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0j = rt.invoke(Call::Static, "java/lang/Double", "doubleToLongBits", "(D)J", &[Value::D(s0d)])?.j();
l1j = s0j;
pc = 23; continue 'run;
}
23 => {
s0j = l1j;
s1j = l1j;
s2i = 32i32;
s1j = ((s1j as u64).wrapping_shr(s2i as u32)) as i64;
s0j = s0j ^ s1j;
s0i = s0j as i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0j = l1j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 28; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0j = l1j;
s1j = -2147483648i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i < 0 { pc = 28; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigInt")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3j = l1j;
s3i = s3j as i32;
s4a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c76::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
28 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigLong")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3j = l1j;
s4a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l3a: Ref = None;
let mut l4j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1d = args.get(1).map_or(0f64, |value| value.d());
    l3a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l1d;
s0j = s0d as i64;
l4j = s0j;
s0j = l4j;
s0d = s0j as f64;
s1d = l1d;
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i != 0 { pc = 20; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = l0a.clone();
s1j = l4j;
s2a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/ConfigNumber").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c90::m10, &[Value::R(s0a.clone()), Value::J(s1j), Value::R(s2a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
20 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigDouble")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3d = l1d;
s4a = l3a.clone();
rt.enter(crate::m0_com_typesafe_config::c60::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::D(s3d), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/ConfigNumber",
    super_name: "com/typesafe/config/impl/AbstractConfigValue",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigOrigin;Ljava/lang/String;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Number;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transformToString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "intValueRangeChecked", descriptor: "(Ljava/lang/String;)I", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "longValue", descriptor: "()J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "doubleValue", descriptor: "()D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x404, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isWhole", descriptor: "()Z", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canEqual", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNumber", descriptor: "(Lcom/typesafe/config/ConfigOrigin;JLjava/lang/String;)Lcom/typesafe/config/impl/ConfigNumber;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newNumber", descriptor: "(Lcom/typesafe/config/ConfigOrigin;DLjava/lang/String;)Lcom/typesafe/config/impl/ConfigNumber;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeReplace", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "originalText", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x420, signature: None, annotations: &[] },
    record: &[],
};
