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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/CaptureTypeImpl", "wildcard", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("io/leangen/geantyref/CaptureTypeImpl", "variable", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getLowerBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
rt.put_field("io/leangen/geantyref/CaptureTypeImpl", "lowerBounds", &s0a, Value::R(s1a.clone()))?;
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
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "variable", "Ljava/lang/reflect/TypeVariable;", &s3a)?.r();
s3a = rt.invoke(Call::Interface, "java/lang/reflect/TypeVariable", "getBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "io/leangen/geantyref/VarMap", "map", "([Ljava/lang/reflect/Type;)[Ljava/lang/reflect/Type;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "wildcard", "Ljava/lang/reflect/WildcardType;", &s0a)?.r();
s0a = rt.invoke(Call::Interface, "java/lang/reflect/WildcardType", "getUpperBounds", "()[Ljava/lang/reflect/Type;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "asList", "([Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
if s0i <= 0 { pc = 79; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = l3a.clone();
s1i = 0i32;
s0a = rt.invoke(Call::Interface, "java/util/List", "get", "(I)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(Obj::class("java/lang/Object"));
if !Rt::strings_equal(&s0a, &s1a) { pc = 79; continue 'run; }
pc = 58; continue 'run;
}
58 => {
s0a = l2a.clone();
s1a = l3a.clone();
s2i = 1i32;
s3a = l3a.clone();
s3i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s3a.clone())])?.i();
s1a = rt.invoke(Call::Interface, "java/util/List", "subList", "(II)Ljava/util/List;", &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)])?.r();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 85; continue 'run;
}
79 => {
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/util/ArrayList", "addAll", "(Ljava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
pc = 85; continue 'run;
}
85 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "java/util/ArrayList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s1a = rt.new_ref_array("java/lang/reflect/Type", s1i)?;
rt.put_field("io/leangen/geantyref/CaptureTypeImpl", "upperBounds", &s0a, Value::R(s1a.clone()))?;
s0a = l2a.clone();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/Type;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/util/ArrayList", "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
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
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "lowerBounds", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/Type;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = rt.get_static("io/leangen/geantyref/CaptureTypeImpl", "$assertionsDisabled", "Z")?.i();
if s0i != 0 { pc = 21; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/Type;", &s0a)?.r();
if s0a.is_some() { pc = 21; continue 'run; }
pc = 13; continue 'run;
}
13 => {
s0a = rt.new_object("java/lang/AssertionError")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/AssertionError", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
21 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "upperBounds", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "[Ljava/lang/reflect/Type;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Ljava/lang/reflect/Type;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/CaptureTypeImpl", "upperBounds", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "variable", "Ljava/lang/reflect/TypeVariable;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "wildcard", "Ljava/lang/reflect/WildcardType;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = Some(rt.intern("capture of "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/CaptureTypeImpl", "wildcard", "Ljava/lang/reflect/WildcardType;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = Some(Obj::class("io/leangen/geantyref/CaptureTypeImpl"));
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "desiredAssertionStatus", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i != 0 { pc = 12; continue 'run; }
pc = 8; continue 'run;
}
8 => {
s0i = 1i32;
pc = 13; continue 'run;
}
12 => {
s0i = 0i32;
pc = 13; continue 'run;
}
13 => {
rt.put_static("io/leangen/geantyref/CaptureTypeImpl", "$assertionsDisabled", Value::I(s0i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/CaptureTypeImpl",
    super_name: "java/lang/Object",
    interfaces: &["io/leangen/geantyref/CaptureType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/reflect/WildcardType;Ljava/lang/reflect/TypeVariable;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/reflect/WildcardType;Ljava/lang/reflect/TypeVariable<*>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "init", descriptor: "(Lio/leangen/geantyref/VarMap;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getLowerBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getUpperBounds", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setUpperBounds", descriptor: "([Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getTypeVariable", descriptor: "()Ljava/lang/reflect/TypeVariable;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/lang/reflect/TypeVariable<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getWildcardType", descriptor: "()Ljava/lang/reflect/WildcardType;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "wildcard", descriptor: "Ljava/lang/reflect/WildcardType;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "variable", descriptor: "Ljava/lang/reflect/TypeVariable;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/reflect/TypeVariable<*>;"), annotations: &[] } }, FieldInfo { name: "lowerBounds", descriptor: "[Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "upperBounds", descriptor: "[Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "$assertionsDisabled", descriptor: "Z", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
