#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0d: f64 = 0f64;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
    l0d = args.get(0).map_or(0f64, |value| value.d());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0d = l0d;
s1d = f64::from_bits(0x0);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 21; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0d = l0d;
s1d = f64::from_bits(0x8000000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { -1 };
if s0i == 0 { pc = 21; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Double", "isFinite", "(D)Z", &[Value::D(s0d)])?.i();
if s0i != 0 { pc = 23; continue 'run; }
pc = 21; continue 'run;
}
21 => {
s0i = 1i32;
return Ok(Value::I(s0i));
}
23 => {
s0d = l0d;
s0i = rt.invoke(Call::Static, "java/lang/Math", "getExponent", "(D)I", &[Value::D(s0d)])?.i();
l2i = s0i;
s0i = l2i;
s1i = -126i32;
if s0i < s1i { pc = 44; continue 'run; }
pc = 34; continue 'run;
}
34 => {
s0i = l2i;
s1i = 127i32;
if s0i > s1i { pc = 44; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = 1i32;
pc = 45; continue 'run;
}
44 => {
s0i = 0i32;
pc = 45; continue 'run;
}
45 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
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
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l4i = s0i;
s0i = 0i32;
l5i = s0i;
s0i = 0i32;
l6i = s0i;
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
l7i = s0i;
s0a = l0a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 37; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = rt.get_static("java/util/Locale", "ROOT", "Ljava/util/Locale;")?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/String", "toUpperCase", "(Ljava/util/Locale;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 37; continue 'run;
}
37 => {
l7i = l7i.wrapping_add(-1i32);
pc = 40; continue 'run;
}
40 => {
s0i = l7i;
if s0i <= 0 { pc = 64; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1i = l7i;
s2i = 1i32;
s1i = s1i.wrapping_sub(s2i);
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 117i32;
if s0i != s1i { pc = 64; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0i = 1i32;
l4i = s0i;
l7i = l7i.wrapping_add(-1i32);
pc = 64; continue 'run;
}
64 => {
s0i = l7i;
s1i = l6i;
if s0i <= s1i { pc = 106; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l0a.clone();
s1i = l6i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 45i32;
if s0i != s1i { pc = 106; continue 'run; }
pc = 82; continue 'run;
}
82 => {
s0i = l4i;
if s0i == 0 { pc = 97; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Negative numbers cannot be unsigned! (both - prefix and u suffix were used)"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
97 => {
s0i = 1i32;
l5i = s0i;
l6i = l6i.wrapping_add(1i32);
pc = 127; continue 'run;
}
106 => {
s0i = l7i;
s1i = l6i;
if s0i <= s1i { pc = 127; continue 'run; }
pc = 113; continue 'run;
}
113 => {
s0a = l0a.clone();
s1i = l6i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 43i32;
if s0i != s1i { pc = 127; continue 'run; }
pc = 124; continue 'run;
}
124 => {
l6i = l6i.wrapping_add(1i32);
pc = 127; continue 'run;
}
127 => {
s0i = 10i32;
l8i = s0i;
s0a = l0a.clone();
s1a = Some(rt.intern("0x"));
s2i = l6i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;I)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == 0 { pc = 152; continue 'run; }
pc = 142; continue 'run;
}
142 => {
s0i = 16i32;
l8i = s0i;
l6i = l6i.wrapping_add(2i32);
pc = 199; continue 'run;
}
152 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s0a.clone())])?.i();
s1i = l6i;
if s0i <= s1i { pc = 182; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s1i = l6i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "charAt", "(I)C", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s1i = 35i32;
if s0i != s1i { pc = 182; continue 'run; }
pc = 172; continue 'run;
}
172 => {
s0i = 16i32;
l8i = s0i;
l6i = l6i.wrapping_add(1i32);
pc = 199; continue 'run;
}
182 => {
s0a = l0a.clone();
s1a = Some(rt.intern("0b"));
s2i = l6i;
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;I)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?.i();
if s0i == 0 { pc = 199; continue 'run; }
pc = 193; continue 'run;
}
193 => {
s0i = 2i32;
l8i = s0i;
l6i = l6i.wrapping_add(2i32);
pc = 199; continue 'run;
}
199 => {
s0a = l0a.clone();
s1i = l6i;
s2i = l7i;
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l0a = s0a.take();
s0i = l5i;
if s0i == 0 { pc = 233; continue 'run; }
pc = 213; continue 'run;
}
213 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("-"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l0a = s0a.take();
pc = 233; continue 'run;
}
233 => {
s0i = l4i;
if s0i == 0 { pc = 242; continue 'run; }
pc = 238; continue 'run;
}
238 => {
s0a = l2a.clone();
pc = 243; continue 'run;
}
242 => {
s0a = l1a.clone();
pc = 243; continue 'run;
}
243 => {
s1a = l0a.clone();
s2i = l8i;
s2a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s2i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0a = match rt.check_cast(s0a.take(), "java/lang/Number") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
258 => {
l9a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l9a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalArgumentException") { s0a = Some(thrown.0); pc = 258; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Float"));
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Double"));
if s0i == 0 { pc = 63; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s0d)])?.d();
l1d = s0d;
s0d = l1d;
s1d = l1d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s1d)])?.d();
s0d = s0d - s1d;
s1d = f64::from_bits(0x3810000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 52; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0d = l1d;
s1d = f64::from_bits(0x43e0000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i > 0 { pc = 52; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0d = l1d;
s0j = s0d as i64;
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("long"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
63 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 81; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
81 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 111; continue 'run; }
pc = 88; continue 'run;
}
88 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Long", name: "parseLong", descriptor: "(Ljava/lang/String;I)J" }, vec![]);
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Long", name: "parseUnsignedLong", descriptor: "(Ljava/lang/String;I)J" }, vec![]);
s3a = Some(rt.intern("l"));
s0a = rt.init("org/spongepowered/configurate/serialize/NumericSerializers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c145::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Long")?;
return Ok(Value::R(s0a.clone()));
}
111 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("long"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Long", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Float"));
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Double"));
if s0i == 0 { pc = 63; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s0d)])?.d();
l1d = s0d;
s0d = l1d;
s1d = l1d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s1d)])?.d();
s0d = s0d - s1d;
s1d = f64::from_bits(0x3810000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 52; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0d = l1d;
s1d = f64::from_bits(0x41dfffffffc00000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i > 0 { pc = 52; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0d = l1d;
s0i = s0d as i32;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
52 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("int"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
63 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 152; continue 'run; }
pc = 70; continue 'run;
}
70 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s1j = 2147483647i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 94; continue 'run; }
pc = 86; continue 'run;
}
86 => {
s0j = l1j;
s1j = -2147483648i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 146; continue 'run; }
pc = 94; continue 'run;
}
94 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Value "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l1j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s3a = Some(rt.intern(" is out of range for an integer (["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = i32::MIN;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(","));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = 2147483647i32;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern("])"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
146 => {
s0j = l1j;
s0i = s0j as i32;
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
152 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 182; continue 'run; }
pc = 159; continue 'run;
}
159 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Integer", name: "parseInt", descriptor: "(Ljava/lang/String;I)I" }, vec![]);
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Integer", name: "parseUnsignedInt", descriptor: "(Ljava/lang/String;I)I" }, vec![]);
s3a = Some(rt.intern("i"));
s0a = rt.init("org/spongepowered/configurate/serialize/NumericSerializers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c145::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Integer")?;
return Ok(Value::R(s0a.clone()));
}
182 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("int"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Double"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Integer", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Long"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/lang/Integer", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Integer", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Float"));
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Double"));
if s0i == 0 { pc = 64; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s0d)])?.d();
l1d = s0d;
s0d = l1d;
s1d = l1d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s1d)])?.d();
s0d = s0d - s1d;
s1d = f64::from_bits(0x3810000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 53; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0d = l1d;
s1d = f64::from_bits(0x40dfffc000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i > 0 { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0d = l1d;
s0i = s0d as i32;
s0i = (s0i as i16) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("short"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 156; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s1j = 32767i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 95; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0j = l1j;
s1j = -32768i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 149; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Value "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l1j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s3a = Some(rt.intern(" is out of range for a short (["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = -32768i32;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(","));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = 32767i32;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern("])"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
149 => {
s0j = l1j;
s0i = s0j as i32;
s0i = (s0i as i16) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
156 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 186; continue 'run; }
pc = 163; continue 'run;
}
163 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Short", name: "parseShort", descriptor: "(Ljava/lang/String;I)S" }, vec![]);
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Short", name: "parseShort", descriptor: "(Ljava/lang/String;I)S" }, vec![]);
s3a = Some(rt.intern("s"));
s0a = rt.init("org/spongepowered/configurate/serialize/NumericSerializers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c145::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Short")?;
return Ok(Value::R(s0a.clone()));
}
186 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("short"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Integer"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Short", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Long"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/lang/Short", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Double"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Short", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Short", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l1j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Float"));
if s0i != 0 { pc = 14; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Double"));
if s0i == 0 { pc = 64; continue 'run; }
pc = 14; continue 'run;
}
14 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0d = rt.invoke(Call::Static, "java/lang/Math", "abs", "(D)D", &[Value::D(s0d)])?.d();
l1d = s0d;
s0d = l1d;
s1d = l1d;
s1d = rt.invoke(Call::Static, "java/lang/Math", "floor", "(D)D", &[Value::D(s1d)])?.d();
s0d = s0d - s1d;
s1d = f64::from_bits(0x3810000000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i >= 0 { pc = 53; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0d = l1d;
s1d = f64::from_bits(0x405fc00000000000);
s0i = if s0d > s1d { 1 } else if s0d == s1d { 0 } else if s0d < s1d { -1 } else { 1 };
if s0i > 0 { pc = 53; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0d = l1d;
s0i = s0d as i32;
s0i = (s0i as i8) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
53 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("byte"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
64 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 154; continue 'run; }
pc = 71; continue 'run;
}
71 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0j = rt.invoke(Call::Virtual, "java/lang/Number", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
l1j = s0j;
s0j = l1j;
s1j = 127i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i > 0 { pc = 95; continue 'run; }
pc = 87; continue 'run;
}
87 => {
s0j = l1j;
s1j = -128i64;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 147; continue 'run; }
pc = 95; continue 'run;
}
95 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Value "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l1j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s3a = Some(rt.intern(" is out of range for a byte (["));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = -128i32;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(","));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = 127i32;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern("])"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
147 => {
s0j = l1j;
s0i = s0j as i32;
s0i = (s0i as i8) as i32;
s0a = rt.invoke(Call::Static, "java/lang/Byte", "valueOf", "(B)Ljava/lang/Byte;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
154 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 184; continue 'run; }
pc = 161; continue 'run;
}
161 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Byte", name: "parseByte", descriptor: "(Ljava/lang/String;I)B" }, vec![]);
s2a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Static, owner: "java/lang/Byte", name: "parseByte", descriptor: "(Ljava/lang/String;I)B" }, vec![]);
s3a = Some(rt.intern("b"));
s0a = rt.init("org/spongepowered/configurate/serialize/NumericSerializers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c145::m2, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())]))?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/Byte")?;
return Ok(Value::R(s0a.clone()));
}
184 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("byte"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Short"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Byte", "shortValue", "()S", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Short", "valueOf", "(S)Ljava/lang/Short;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Integer"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 38; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Byte", "intValue", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
38 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Double"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 57; continue 'run; }
pc = 49; continue 'run;
}
49 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Byte", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
57 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Long"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 76; continue 'run; }
pc = 68; continue 'run;
}
68 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Virtual, "java/lang/Byte", "longValue", "()J", &[Value::R(s0a.clone())])?.j();
s0a = rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)])?.r();
return Ok(Value::R(s0a.clone()));
}
76 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Byte", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 18; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
18 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 78; continue 'run; }
pc = 25; continue 'run;
}
25 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("d"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 48; continue 'run; }
pc = 39; continue 'run;
}
39 => {
s0a = l1a.clone();
s1a = Some(rt.intern("D"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 60; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = l1a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l1a = s0a.take();
pc = 60; continue 'run;
}
60 => {
s0a = l1a.clone();
s0d = match rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.d();
s0a = match rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
68 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
78 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("double"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Double", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l1d: f64 = 0f64;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0f: f32 = 0f32;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/Number"));
if s0i == 0 { pc = 60; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/Number")?;
s0d = rt.invoke(Call::Virtual, "java/lang/Number", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
l1d = s0d;
s0d = l1d;
s0i = rt.init("org/spongepowered/configurate/serialize/NumericSerializers").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c145::m1, &[Value::D(s0d)]))?.i();
if s0i != 0 { pc = 54; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Value "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3d = l1d;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(D)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::D(s3d)])?.r();
s3a = Some(rt.intern(" cannot be represented as a float without significant loss of precision"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
54 => {
s0d = l1d;
s0f = s0d as f32;
s0a = rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)])?.r();
return Ok(Value::R(s0a.clone()));
}
60 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/CharSequence"));
if s0i == 0 { pc = 120; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Object", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l1a = s0a.take();
s0a = l1a.clone();
s1a = Some(rt.intern("f"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 90; continue 'run; }
pc = 81; continue 'run;
}
81 => {
s0a = l1a.clone();
s1a = Some(rt.intern("F"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "endsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 102; continue 'run; }
pc = 90; continue 'run;
}
90 => {
s0a = l1a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s2a.clone())])?.i();
s3i = 1i32;
s2i = s2i.wrapping_sub(s3i);
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(II)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
l1a = s0a.take();
pc = 102; continue 'run;
}
102 => {
s0a = l1a.clone();
s0f = match rt.invoke(Call::Static, "java/lang/Float", "parseFloat", "(Ljava/lang/String;)F", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.f();
s0a = match rt.invoke(Call::Static, "java/lang/Float", "valueOf", "(F)Ljava/lang/Float;", &[Value::F(s0f)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
110 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
120 => {
s0a = rt.new_object("org/spongepowered/configurate/serialize/CoercionFailedException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3a = Some(rt.intern("float"));
rt.enter(crate::m1_org_spongepowered_configurate_core::c135::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 110; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s1a = Some(Obj::class("java/lang/Double"));
s0i = rt.invoke(Call::Interface, "java/util/function/Predicate", "test", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 19; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Virtual, "java/lang/Float", "doubleValue", "()D", &[Value::R(s0a.clone())])?.d();
s0a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)])?.r();
return Ok(Value::R(s0a.clone()));
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/Float", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("java/lang/Float"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m14, descriptor: "(Ljava/lang/Float;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m13, descriptor: "(Ljava/lang/Object;)Ljava/lang/Float;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "FLOAT", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Double"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m12, descriptor: "(Ljava/lang/Double;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m11, descriptor: "(Ljava/lang/Object;)Ljava/lang/Double;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "DOUBLE", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Byte"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m10, descriptor: "(Ljava/lang/Byte;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m9, descriptor: "(Ljava/lang/Object;)Ljava/lang/Byte;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "BYTE", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Short"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m8, descriptor: "(Ljava/lang/Short;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m7, descriptor: "(Ljava/lang/Object;)Ljava/lang/Short;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "SHORT", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Integer"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m6, descriptor: "(Ljava/lang/Integer;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m5, descriptor: "(Ljava/lang/Object;)Ljava/lang/Integer;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "INTEGER", Value::R(s0a.clone()))?;
s0a = Some(Obj::class("java/lang/Long"));
s1a = rt.make_lambda("java/util/function/BiFunction", "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m4, descriptor: "(Ljava/lang/Long;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true }, vec![]);
s2a = rt.make_lambda("org/spongepowered/configurate/util/CheckedFunction", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m1_org_spongepowered_configurate_core::c145::m3, descriptor: "(Ljava/lang/Object;)Ljava/lang/Long;", is_static: true }, vec![]);
s0a = rt.init("org/spongepowered/configurate/serialize/TypeSerializer").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c153::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_static("org/spongepowered/configurate/serialize/NumericSerializers", "LONG", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/serialize/NumericSerializers",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canRepresentDoubleAsFloat", descriptor: "(D)Z", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parseNumber", descriptor: "(Ljava/lang/String;Ljava/util/function/BiFunction;Ljava/util/function/BiFunction;Ljava/lang/String;)Ljava/lang/Number;", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Number;>(Ljava/lang/String;Ljava/util/function/BiFunction<Ljava/lang/String;Ljava/lang/Integer;TT;>;Ljava/util/function/BiFunction<Ljava/lang/String;Ljava/lang/Integer;TT;>;Ljava/lang/String;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$11", descriptor: "(Ljava/lang/Object;)Ljava/lang/Long;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$10", descriptor: "(Ljava/lang/Long;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$9", descriptor: "(Ljava/lang/Object;)Ljava/lang/Integer;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$8", descriptor: "(Ljava/lang/Integer;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$7", descriptor: "(Ljava/lang/Object;)Ljava/lang/Short;", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$6", descriptor: "(Ljava/lang/Short;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$5", descriptor: "(Ljava/lang/Object;)Ljava/lang/Byte;", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$4", descriptor: "(Ljava/lang/Byte;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$3", descriptor: "(Ljava/lang/Object;)Ljava/lang/Double;", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$2", descriptor: "(Ljava/lang/Double;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$1", descriptor: "(Ljava/lang/Object;)Ljava/lang/Float;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$static$0", descriptor: "(Ljava/lang/Float;Ljava/util/function/Predicate;)Ljava/lang/Object;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EPSILON", descriptor: "F", is_static: true, constant: Some(Constant::Float(f32::from_bits(0x800000))), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "FLOAT", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Float;>;"), annotations: &[] } }, FieldInfo { name: "DOUBLE", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Double;>;"), annotations: &[] } }, FieldInfo { name: "BYTE", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Byte;>;"), annotations: &[] } }, FieldInfo { name: "SHORT", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Short;>;"), annotations: &[] } }, FieldInfo { name: "INTEGER", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "LONG", descriptor: "Lorg/spongepowered/configurate/serialize/ScalarSerializer;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: Some("Lorg/spongepowered/configurate/serialize/ScalarSerializer<Ljava/lang/Long;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
