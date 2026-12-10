#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("io/leangen/geantyref/ParameterizedTypeImpl", "rawType", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "rawType", "Ljava/lang/Class;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i != 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/lang/reflect/ParameterizedType")?;
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
if Rt::strings_equal(&s0a, &s1a) { pc = 67; continue 'run; }
pc = 19; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getOwnerType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 35; continue 'run;
}
35 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "rawType", "Ljava/lang/Class;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 51; continue 'run;
}
51 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getActualTypeArguments", "()[Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "equals", "([Ljava/lang/Object;[Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 71; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0i = 1i32;
pc = 72; continue 'run;
}
71 => {
s0i = 0i32;
pc = 72; continue 'run;
}
72 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = rt.invoke(Call::Static, "java/util/Arrays", "hashCode", "([Ljava/lang/Object;)I", &[Value::R(s0a.clone())])?.i();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.invoke(Call::Static, "java/util/Objects", "hashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "rawType", "Ljava/lang/Class;", &s1a)?.r();
s1i = rt.invoke(Call::Static, "java/util/Objects", "hashCode", "(Ljava/lang/Object;)I", &[Value::R(s1a.clone())])?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
l1a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "rawType", "Ljava/lang/Class;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s0a)?.r();
if s0a.is_none() { pc = 135; continue 'run; }
pc = 23; continue 'run;
}
23 => {
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m44, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 46i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = i32::from(rt.instance_of(&s0a, "java/lang/reflect/ParameterizedType"));
if s0i == 0 { pc = 89; continue 'run; }
pc = 50; continue 'run;
}
50 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/reflect/ParameterizedType")?;
s1a = rt.invoke(Call::Interface, "java/lang/reflect/ParameterizedType", "getRawType", "()Ljava/lang/reflect/Type;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 36i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 117; continue 'run;
}
89 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "ownerType", "Ljava/lang/reflect/Type;", &s1a)?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Class")?;
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1i = 36i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
pc = 117; continue 'run;
}
117 => {
l3a = s0a.take();
s0a = l2a.clone();
s1a = l3a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/String", "startsWith", "(Ljava/lang/String;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 135; continue 'run; }
pc = 126; continue 'run;
}
126 => {
s0a = l2a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/String", "length", "()I", &[Value::R(s1a.clone())])?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/String", "substring", "(I)Ljava/lang/String;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l2a = s0a.take();
pc = 135; continue 'run;
}
135 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
if s0i == 0 { pc = 209; continue 'run; }
pc = 149; continue 'run;
}
149 => {
s0a = l1a.clone();
s1i = 60i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0i = 0i32;
l3i = s0i;
pc = 158; continue 'run;
}
158 => {
s0i = l3i;
s1a = l0a.clone();
s1a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s1a)?.r();
s1i = rt.array_length(&s1a)?;
if s0i >= s1i { pc = 202; continue 'run; }
pc = 167; continue 'run;
}
167 => {
s0a = l0a.clone();
s0a = rt.get_field("io/leangen/geantyref/ParameterizedTypeImpl", "actualTypeArguments", "[Ljava/lang/reflect/Type;", &s0a)?.r();
s1i = l3i;
s0a = rt.array_load(&s0a, s1i)?.r();
l4a = s0a.take();
s0i = l3i;
if s0i == 0 { pc = 186; continue 'run; }
pc = 179; continue 'run;
}
179 => {
s0a = l1a.clone();
s1a = Some(rt.intern(", "));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 186; continue 'run;
}
186 => {
s0a = l1a.clone();
s1a = l4a.clone();
s1a = rt.init("io/leangen/geantyref/GenericTypeReflector").and_then(|()| rt.enter(crate::m3_io_leangen_geantyref_geantyref::c6::m44, &[Value::R(s1a.clone())]))?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3i = l3i.wrapping_add(1i32);
pc = 158; continue 'run;
}
202 => {
s0a = l1a.clone();
s1i = 62i32;
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(C)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 209; continue 'run;
}
209 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "io/leangen/geantyref/ParameterizedTypeImpl",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/reflect/ParameterizedType"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/Class;[Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/lang/Class<*>;[Ljava/lang/reflect/Type;Ljava/lang/reflect/Type;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getRawType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getActualTypeArguments", descriptor: "()[Ljava/lang/reflect/Type;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getOwnerType", descriptor: "()Ljava/lang/reflect/Type;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "rawType", descriptor: "Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: Some("Ljava/lang/Class<*>;"), annotations: &[] } }, FieldInfo { name: "actualTypeArguments", descriptor: "[Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }, FieldInfo { name: "ownerType", descriptor: "Ljava/lang/reflect/Type;", is_static: false, constant: None, meta: Meta { access: 0x12, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
