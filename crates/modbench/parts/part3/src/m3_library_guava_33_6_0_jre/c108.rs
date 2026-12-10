#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/google/common/base/Absent").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c6::m0, &[]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/google/common/base/Present")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.init("com/google/common/base/Preconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c115::m51, &[Value::R(s2a.clone())]))?.r();
rt.enter(crate::m3_library_guava_33_6_0_jre::c134::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.invoke(Call::Virtual, "com/google/common/base/Optional", "orNull", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Optional", "ofNullable", "(Ljava/lang/Object;)Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/base/Optional",
    super_name: "java/lang/Object",
    interfaces: &["java/io/Serializable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "absent", descriptor: "()Lcom/google/common/base/Optional;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>()Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/Optional;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;)Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromNullable", descriptor: "(Ljava/lang/Object;)Lcom/google/common/base/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;)Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "fromJavaUtil", descriptor: "(Ljava/util/Optional;)Lcom/google/common/base/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Optional<TT;>;)Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toJavaUtil", descriptor: "(Lcom/google/common/base/Optional;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Optional<TT;>;)Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toJavaUtil", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPresent", descriptor: "()Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Lcom/google/common/base/Optional;)Lcom/google/common/base/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/base/Optional<+TT;>;)Lcom/google/common/base/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Lcom/google/common/base/Supplier;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Lcom/google/common/base/Supplier<+TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "orNull", descriptor: "()Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSet", descriptor: "()Ljava/util/Set;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Set<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "transform", descriptor: "(Lcom/google/common/base/Function;)Lcom/google/common/base/Optional;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<V:Ljava/lang/Object;>(Lcom/google/common/base/Function<-TT;TV;>;)Lcom/google/common/base/Optional<TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "presentInstances", descriptor: "(Ljava/lang/Iterable;)Ljava/lang/Iterable;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<+Lcom/google/common/base/Optional<+TT;>;>;)Ljava/lang/Iterable<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$presentInstances$0", descriptor: "(Ljava/lang/Iterable;)Ljava/util/Iterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(0)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/errorprone/annotations/DoNotMock;", "Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;Ljava/io/Serializable;"), annotations: &[Annotation { descriptor: "Lcom/google/errorprone/annotations/DoNotMock;", values: &[("value", AnnotationValue::Str("Use Optional.of(value) or Optional.absent()"))] }] },
    record: &[],
};
