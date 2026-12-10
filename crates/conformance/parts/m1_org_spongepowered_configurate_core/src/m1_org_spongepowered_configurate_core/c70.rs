#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4a = args.get(4).map_or(None, |value| value.r());
    l5a = args.get(5).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$recordComponents", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$constructorParams", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$clazzConstructor", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = l5a.clone();
rt.put_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$target", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$recordComponents", "[Ljava/lang/reflect/AnnotatedElement;", &s0a)?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_ref_array("java/lang/Object", s0i)?;
return Ok(Value::R(s0a.clone()));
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
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
l2i = s0i;
s0a = l1a.clone();
s0i = rt.array_length(&s0a)?;
l3i = s0i;
pc = 5; continue 'run;
}
5 => {
s0i = l2i;
s1i = l3i;
if s0i >= s1i { pc = 46; continue 'run; }
pc = 10; continue 'run;
}
10 => {
s0a = l1a.clone();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 40; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = l0a.clone();
s0a = rt.get_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$constructorParams", "[Ljava/lang/Class;", &s0a)?.r();
s1i = l2i;
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Class", "isPrimitive", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 40; continue 'run; }
pc = 28; continue 'run;
}
28 => {
s0a = l1a.clone();
s1i = l2i;
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$constructorParams", "[Ljava/lang/Class;", &s2a)?.r();
s3i = l2i;
s2a = rt.array_load(&s2a, s3i)?.r();
s2a = rt.init("org/spongepowered/configurate/util/Types").and_then(|()| rt.enter(crate::m1_org_spongepowered_configurate_core::c198::m4, &[Value::R(s2a.clone())]))?.r();
rt.array_store(&s0a, s1i, Value::R(s2a.clone()))?;
pc = 40; continue 'run;
}
40 => {
l2i = l2i.wrapping_add(1i32);
pc = 5; continue 'run;
}
46 => {
s0a = l0a.clone();
s0a = match rt.get_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$clazzConstructor", "Ljava/lang/reflect/Constructor;", &s0a) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = l1a.clone();
s0a = match rt.invoke(Call::Virtual, "java/lang/reflect/Constructor", "newInstance", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
return Ok(Value::R(s0a.clone()));
}
55 => {
l2a = s0a.take();
s0a = rt.new_object("org/spongepowered/configurate/serialize/SerializationException")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "val$target", "Ljava/lang/reflect/AnnotatedType;", &s2a)?.r();
s2a = rt.invoke(Call::Interface, "java/lang/reflect/AnnotatedType", "getType", "()Ljava/lang/reflect/Type;", &[Value::R(s2a.clone())])?.r();
s3a = l2a.clone();
rt.enter(crate::m1_org_spongepowered_configurate_core::c150::m4, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/InstantiationException") { s0a = Some(thrown.0); pc = 55; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/IllegalAccessException") { s0a = Some(thrown.0); pc = 55; continue 'run; } if rt.instance_of(&Some(thrown.0.clone()), "java/lang/reflect/InvocationTargetException") { s0a = Some(thrown.0); pc = 55; continue 'run; } return Err(thrown); }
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
s1a = rt.check_cast(s1a.take(), "[Ljava/lang/Object;")?;
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "complete", "([Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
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
s0a = rt.invoke(Call::Virtual, "org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1", "begin", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/objectmapping/RecordFieldDiscoverer$1",
    super_name: "java/lang/Object",
    interfaces: &["org/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lorg/spongepowered/configurate/objectmapping/RecordFieldDiscoverer;[Ljava/lang/reflect/AnnotatedElement;[Ljava/lang/Class;Ljava/lang/reflect/Constructor;Ljava/lang/reflect/AnnotatedType;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "begin", descriptor: "()[Ljava/lang/Object;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "([Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "canCreateInstances", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "complete", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "begin", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "val$recordComponents", descriptor: "[Ljava/lang/reflect/AnnotatedElement;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$constructorParams", descriptor: "[Ljava/lang/Class;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$clazzConstructor", descriptor: "Ljava/lang/reflect/Constructor;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "val$target", descriptor: "Ljava/lang/reflect/AnnotatedType;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lorg/spongepowered/configurate/objectmapping/RecordFieldDiscoverer;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: Some("Ljava/lang/Object;Lorg/spongepowered/configurate/objectmapping/FieldDiscoverer$InstanceFactory<[Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
