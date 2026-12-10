#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l6i: i32 = 0i32;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 229; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "unwrapped", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l2a = s0a.take();
s0a = rt.get_static("com/typesafe/config/impl/DefaultTransformer$2", "$SwitchMap$com$typesafe$config$ConfigValueType", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 64, 2i32 => 119, 3i32 => 140, 4i32 => 220, 5i32 => 223, 6i32 => 226, _ => 226 }; continue 'run;
}
64 => {
s0a = l2a.clone();
s0j = match rt.invoke(Call::Static, "java/lang/Long", "parseLong", "(Ljava/lang/String;)J", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
s0a = match rt.invoke(Call::Static, "java/lang/Long", "valueOf", "(J)Ljava/lang/Long;", &[Value::J(s0j)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
l3a = s0a.take();
s0a = match rt.new_object("com/typesafe/config/impl/ConfigLong") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s3a = l3a.clone();
s3j = match rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.j();
s4a = l2a.clone();
match rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
89 => {
l3a = s0a.take();
s0a = l2a.clone();
s0d = match rt.invoke(Call::Static, "java/lang/Double", "parseDouble", "(Ljava/lang/String;)D", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.d();
s0a = match rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s0d)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
l3a = s0a.take();
s0a = match rt.new_object("com/typesafe/config/impl/ConfigDouble") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s3a = l3a.clone();
s3d = match rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.d();
s4a = l2a.clone();
match rt.enter(crate::m0_com_typesafe_config::c60::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::D(s3d), Value::R(s4a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
return Ok(Value::R(s0a.clone()));
}
115 => {
l3a = s0a.take();
pc = 226; continue 'run;
}
119 => {
s0a = l2a.clone();
s1a = Some(rt.intern("null"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 226; continue 'run; }
pc = 128; continue 'run;
}
128 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNull")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c89::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
140 => {
s0a = l2a.clone();
s1a = Some(rt.intern("true"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 167; continue 'run; }
pc = 149; continue 'run;
}
149 => {
s0a = l2a.clone();
s1a = Some(rt.intern("yes"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 167; continue 'run; }
pc = 158; continue 'run;
}
158 => {
s0a = l2a.clone();
s1a = Some(rt.intern("on"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 180; continue 'run; }
pc = 167; continue 'run;
}
167 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
180 => {
s0a = l2a.clone();
s1a = Some(rt.intern("false"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 207; continue 'run; }
pc = 189; continue 'run;
}
189 => {
s0a = l2a.clone();
s1a = Some(rt.intern("no"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i != 0 { pc = 207; continue 'run; }
pc = 198; continue 'run;
}
198 => {
s0a = l2a.clone();
s1a = Some(rt.intern("off"));
s0i = rt.invoke(Call::Virtual, "java/lang/String", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 226; continue 'run; }
pc = 207; continue 'run;
}
207 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
220 => {
pc = 226; continue 'run;
}
223 => {
pc = 226; continue 'run;
}
226 => {
pc = 525; continue 'run;
}
229 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "STRING", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 312; continue 'run; }
pc = 236; continue 'run;
}
236 => {
s0a = rt.get_static("com/typesafe/config/impl/DefaultTransformer$2", "$SwitchMap$com$typesafe$config$ConfigValueType", "[I")?.r();
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/ConfigValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 284, 2i32 => 300, 3i32 => 284, 4i32 => 306, 5i32 => 303, 6i32 => 309, _ => 309 }; continue 'run;
}
284 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Quoted")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l0a.clone();
s3a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "transformToString", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c95::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
300 => {
pc = 309; continue 'run;
}
303 => {
pc = 309; continue 'run;
}
306 => {
pc = 309; continue 'run;
}
309 => {
pc = 525; continue 'run;
}
312 => {
s0a = l1a.clone();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "LIST", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 525; continue 'run; }
pc = 319; continue 'run;
}
319 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "valueType", "()Lcom/typesafe/config/ConfigValueType;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/ConfigValueType", "OBJECT", "Lcom/typesafe/config/ConfigValueType;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 525; continue 'run; }
pc = 329; continue 'run;
}
329 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigObject")?;
l2a = s0a.take();
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
l3a = s0a.take();
s0a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "keySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 353; continue 'run;
}
353 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 421; continue 'run; }
pc = 363; continue 'run;
}
363 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l5a = s0a.take();
s0a = l5a.clone();
s1i = 10i32;
s0i = match rt.invoke(Call::Static, "java/lang/Integer", "parseInt", "(Ljava/lang/String;I)I", &[Value::R(s0a.clone()), Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
l6i = s0i;
s0i = l6i;
if s0i >= 0 { pc = 392; continue 'run; }
pc = 389; continue 'run;
}
389 => {
pc = 353; continue 'run;
}
392 => {
s0a = l3a.clone();
s1i = l6i;
s1a = match rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s1i)]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s2a = l2a.clone();
s3a = l5a.clone();
s2a = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigObject", "get", "(Ljava/lang/Object;)Lcom/typesafe/config/impl/AbstractConfigValue;", &[Value::R(s2a.clone()), Value::R(s3a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s0a = match rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
pc = 418; continue 'run;
}
413 => {
l7a = s0a.take();
pc = 353; continue 'run;
}
418 => {
pc = 353; continue 'run;
}
421 => {
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Map", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 525; continue 'run; }
pc = 430; continue 'run;
}
430 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s1a = rt.new_object("com/typesafe/config/impl/DefaultTransformer$1")?;
s2a = s1a.clone(); 
rt.enter(crate::m0_com_typesafe_config::c99::m0, &[Value::R(s2a.clone())])?;
rt.invoke(Call::Static, "java/util/Collections", "sort", "(Ljava/util/List;Ljava/util/Comparator;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "()V", &[Value::R(s1a.clone())])?;
l5a = s0a.take();
s0a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l6a = s0a.take();
pc = 473; continue 'run;
}
473 => {
s0a = l6a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 511; continue 'run; }
pc = 483; continue 'run;
}
483 => {
s0a = l6a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l7a = s0a.take();
s0a = l5a.clone();
s1a = l7a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 473; continue 'run;
}
511 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "origin", "()Lcom/typesafe/config/impl/SimpleConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s3a = l5a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
525 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 89; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 115; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 413; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NumberFormatException") { s0a = Some(thrown.0); pc = 413; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/DefaultTransformer",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lcom/typesafe/config/impl/AbstractConfigValue;Lcom/typesafe/config/ConfigValueType;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
