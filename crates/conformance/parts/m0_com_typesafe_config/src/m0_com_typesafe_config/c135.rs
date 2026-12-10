#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", Value::R(s0a.clone()))?;
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "BOOLEAN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 24; continue 'run;
}
23 => {
l0a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "NULL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 39; continue 'run;
}
38 => {
l0a = s0a.take();
pc = 39; continue 'run;
}
39 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "INT", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
s2i = 3i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 54; continue 'run;
}
53 => {
l0a = s0a.take();
pc = 54; continue 'run;
}
54 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LONG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.i();
s2i = 4i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 69; continue 'run;
}
68 => {
l0a = s0a.take();
pc = 69; continue 'run;
}
69 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "DOUBLE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.i();
s2i = 5i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
pc = 84; continue 'run;
}
83 => {
l0a = s0a.take();
pc = 84; continue 'run;
}
84 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "STRING", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.i();
s2i = 6i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
pc = 100; continue 'run;
}
99 => {
l0a = s0a.take();
pc = 100; continue 'run;
}
100 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "LIST", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.i();
s2i = 7i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } };
pc = 116; continue 'run;
}
115 => {
l0a = s0a.take();
pc = 116; continue 'run;
}
116 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "OBJECT", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedValueType;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } }.i();
s2i = 8i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741831; continue 'run; } };
pc = 132; continue 'run;
}
131 => {
l0a = s0a.take();
pc = 132; continue 'run;
}
132 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedField").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c137::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", Value::R(s0a.clone()))?;
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_DESCRIPTION", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741832; continue 'run; } };
pc = 156; continue 'run;
}
155 => {
l0a = s0a.take();
pc = 156; continue 'run;
}
156 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741833; continue 'run; } };
pc = 171; continue 'run;
}
170 => {
l0a = s0a.take();
pc = 171; continue 'run;
}
171 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_END_LINE_NUMBER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } }.i();
s2i = 3i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741834; continue 'run; } };
pc = 186; continue 'run;
}
185 => {
l0a = s0a.take();
pc = 186; continue 'run;
}
186 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741835; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_TYPE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741835; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741835; continue 'run; } }.i();
s2i = 4i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741835; continue 'run; } };
pc = 201; continue 'run;
}
200 => {
l0a = s0a.take();
pc = 201; continue 'run;
}
201 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741836; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741836; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741836; continue 'run; } }.i();
s2i = 5i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741836; continue 'run; } };
pc = 216; continue 'run;
}
215 => {
l0a = s0a.take();
pc = 216; continue 'run;
}
216 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741837; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741837; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741837; continue 'run; } }.i();
s2i = 6i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741837; continue 'run; } };
pc = 232; continue 'run;
}
231 => {
l0a = s0a.take();
pc = 232; continue 'run;
}
232 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741838; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741838; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741838; continue 'run; } }.i();
s2i = 7i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741838; continue 'run; } };
pc = 248; continue 'run;
}
247 => {
l0a = s0a.take();
pc = 248; continue 'run;
}
248 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741839; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_URL", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741839; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741839; continue 'run; } }.i();
s2i = 8i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741839; continue 'run; } };
pc = 264; continue 'run;
}
263 => {
l0a = s0a.take();
pc = 264; continue 'run;
}
264 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741840; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_RESOURCE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741840; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741840; continue 'run; } }.i();
s2i = 9i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741840; continue 'run; } };
pc = 280; continue 'run;
}
279 => {
l0a = s0a.take();
pc = 280; continue 'run;
}
280 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741841; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ORIGIN_NULL_COMMENTS", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741841; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741841; continue 'run; } }.i();
s2i = 10i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741841; continue 'run; } };
pc = 296; continue 'run;
}
295 => {
l0a = s0a.take();
pc = 296; continue 'run;
}
296 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741842; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741842; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741842; continue 'run; } }.i();
s2i = 11i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741842; continue 'run; } };
pc = 312; continue 'run;
}
311 => {
l0a = s0a.take();
pc = 312; continue 'run;
}
312 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741843; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_VALUE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741843; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741843; continue 'run; } }.i();
s2i = 12i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741843; continue 'run; } };
pc = 328; continue 'run;
}
327 => {
l0a = s0a.take();
pc = 328; continue 'run;
}
328 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741844; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_WAS_CONFIG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741844; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741844; continue 'run; } }.i();
s2i = 13i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741844; continue 'run; } };
pc = 344; continue 'run;
}
343 => {
l0a = s0a.take();
pc = 344; continue 'run;
}
344 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741845; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_DATA", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741845; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741845; continue 'run; } }.i();
s2i = 14i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741845; continue 'run; } };
pc = 360; continue 'run;
}
359 => {
l0a = s0a.take();
pc = 360; continue 'run;
}
360 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741846; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_ORIGIN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741846; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741846; continue 'run; } }.i();
s2i = 15i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741846; continue 'run; } };
pc = 376; continue 'run;
}
375 => {
l0a = s0a.take();
pc = 376; continue 'run;
}
376 => {
s0a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741847; continue 'run; } }.r();
s1a = match rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "UNKNOWN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741847; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741847; continue 'run; } }.i();
s2i = 16i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741847; continue 'run; } };
pc = 392; continue 'run;
}
391 => {
l0a = s0a.take();
pc = 392; continue 'run;
}
392 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 23; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 38; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 53; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 68; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 83; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 99; continue 'run; } return Err(thrown); }
1073741830 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 115; continue 'run; } return Err(thrown); }
1073741831 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 131; continue 'run; } return Err(thrown); }
1073741832 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 155; continue 'run; } return Err(thrown); }
1073741833 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 170; continue 'run; } return Err(thrown); }
1073741834 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 185; continue 'run; } return Err(thrown); }
1073741835 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 200; continue 'run; } return Err(thrown); }
1073741836 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 215; continue 'run; } return Err(thrown); }
1073741837 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 231; continue 'run; } return Err(thrown); }
1073741838 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 247; continue 'run; } return Err(thrown); }
1073741839 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 263; continue 'run; } return Err(thrown); }
1073741840 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 279; continue 'run; } return Err(thrown); }
1073741841 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 295; continue 'run; } return Err(thrown); }
1073741842 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 311; continue 'run; } return Err(thrown); }
1073741843 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 327; continue 'run; } return Err(thrown); }
1073741844 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 343; continue 'run; } return Err(thrown); }
1073741845 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 359; continue 'run; } return Err(thrown); }
1073741846 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 375; continue 'run; } return Err(thrown); }
1073741847 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 391; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SerializedConfigValue$1",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }, FieldInfo { name: "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x1020, signature: None, annotations: &[] },
    record: &[],
};
