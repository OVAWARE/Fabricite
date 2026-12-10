#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0i: i32 = 0i32;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(rt.intern("java.sql.Date"));
s0a = match rt.invoke(Call::Static, "java/lang/Class", "forName", "(Ljava/lang/String;)Ljava/lang/Class;", &[Value::R(s0a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s0i = 1i32;
l0i = s0i;
pc = 14; continue 'run;
}
11 => {
l1a = s0a.take();
s0i = 0i32;
l0i = s0i;
pc = 14; continue 'run;
}
14 => {
s0i = l0i;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "SUPPORTS_SQL_TYPES", Value::I(s0i))?;
s0i = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "SUPPORTS_SQL_TYPES", "Z")?.i();
if s0i == 0 { pc = 100; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s0a = rt.new_object("com/google/gson/internal/sql/SqlTypesSupport$1")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("java/sql/Date"));
rt.enter(crate::m5_library_gson::c208::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_DATE_TYPE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/google/gson/internal/sql/SqlTypesSupport$2")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("java/sql/Timestamp"));
rt.enter(crate::m5_library_gson::c209::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_DATE_TYPE", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/internal/sql/SqlDateTypeAdapter", "FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/internal/sql/SqlTimeTypeAdapter", "FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIME_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.get_static("com/google/gson/internal/sql/SqlTimestampTypeAdapter", "FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_FACTORY", Value::R(s0a.clone()))?;
s0i = 3i32;
s0a = rt.new_ref_array("com/google/gson/TypeAdapterFactory", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "TIME_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_FACTORY", "Lcom/google/gson/TypeAdapterFactory;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Collections", "unmodifiableList", "(Ljava/util/List;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "SQL_TYPE_FACTORIES", Value::R(s0a.clone()))?;
pc = 126; continue 'run;
}
100 => {
s0a = None;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_DATE_TYPE", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_DATE_TYPE", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "DATE_FACTORY", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIME_FACTORY", Value::R(s0a.clone()))?;
s0a = None;
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "TIMESTAMP_FACTORY", Value::R(s0a.clone()))?;
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyList", "()Ljava/util/List;", &[])?.r();
rt.put_static("com/google/gson/internal/sql/SqlTypesSupport", "SQL_TYPE_FACTORIES", Value::R(s0a.clone()))?;
pc = 126; continue 'run;
}
126 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/ClassNotFoundException") { s0a = Some(thrown.0); pc = 11; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/gson/internal/sql/SqlTypesSupport",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "SUPPORTS_SQL_TYPES", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DATE_DATE_TYPE", descriptor: "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<+Ljava/util/Date;>;"), annotations: &[] } }, FieldInfo { name: "TIMESTAMP_DATE_TYPE", descriptor: "Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lcom/google/gson/internal/bind/DefaultDateTypeAdapter$DateType<+Ljava/util/Date;>;"), annotations: &[] } }, FieldInfo { name: "DATE_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TIME_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TIMESTAMP_FACTORY", descriptor: "Lcom/google/gson/TypeAdapterFactory;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SQL_TYPE_FACTORIES", descriptor: "Ljava/util/List;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Ljava/util/List<Lcom/google/gson/TypeAdapterFactory;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
