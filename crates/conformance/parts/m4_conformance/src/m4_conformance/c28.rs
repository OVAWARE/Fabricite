#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = Some(rt.intern("alpha"));
rt.put_field("conf/Conformance$Settings", "name", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 5i32;
rt.put_field("conf/Conformance$Settings", "maxCount", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1d = f64::from_bits(0x3fe0000000000000);
rt.put_field("conf/Conformance$Settings", "ratio", &s0a, Value::D(s1d))?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("conf/Conformance$Settings", "enabled", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("x"));
s4a = Some(rt.intern("y"));
s3a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("conf/Conformance$Settings", "tags", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedHashMap")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("a"));
s4i = 1i32;
s4a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s4i)])?.r();
s3a = rt.invoke(Call::Static, "java/util/Map", "of", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("conf/Conformance$Settings", "limits", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("conf/Conformance$Inner")?;
s2a = s1a.clone(); 
rt.enter(crate::m4_conformance::c18::m0, &[Value::R(s2a.clone())])?;
rt.put_field("conf/Conformance$Settings", "inner", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 9i32;
rt.put_field("conf/Conformance$Settings", "skipped", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1i = 2i32;
s0i = s0i.wrapping_mul(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 1i32;
rt.put_static("conf/Conformance$Settings", "shared", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "conf/Conformance$Settings",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "twice", descriptor: "(I)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[Annotation { descriptor: "Lconf/Conformance$Note;", values: &[("value", AnnotationValue::Str("the name"))] }] } }, FieldInfo { name: "maxCount", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[Annotation { descriptor: "Lcom/google/gson/annotations/SerializedName;", values: &[("value", AnnotationValue::Str("max_count"))] }] } }, FieldInfo { name: "ratio", descriptor: "D", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "enabled", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "tags", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "limits", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Map<Ljava/lang/String;Ljava/lang/Integer;>;"), annotations: &[] } }, FieldInfo { name: "inner", descriptor: "Lconf/Conformance$Inner;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "skipped", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x80, signature: None, annotations: &[] } }, FieldInfo { name: "shared", descriptor: "I", is_static: true, constant: None, meta: Meta { access: 0x8, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
