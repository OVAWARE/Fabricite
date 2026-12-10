#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2j: i64 = 0i64;
let mut l4a: Ref = None;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2j = args.get(2).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
l4a = s0a.take();
s0j = l2j;
s1a = Some(rt.intern("distance"));
s0j = rt.init("com/google/common/collect/CollectPreconditions").and_then(|()| rt.enter(crate::m3_library_guava_33_6_0_jre::c366::m2, &[Value::J(s0j), Value::R(s1a.clone())]))?.j();
s0j = 0i64;
l5j = s0j;
pc = 13; continue 'run;
}
13 => {
s0j = l5j;
s1j = l2j;
s0i = s0j.cmp(&s1j) as i32;
if s0i >= 0 { pc = 83; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = l4a.clone();
s0a = rt.invoke(Call::Virtual, "com/google/common/collect/DiscreteDomain", "next", "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l4a = s0a.take();
s0a = l4a.clone();
if s0a.is_some() { pc = 74; continue 'run; }
pc = 33; continue 'run;
}
33 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("overflowed computing offset("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(", "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3j = l2j;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(J)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::J(s3j)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
74 => {
s0j = l5j;
s1j = 1i64;
s0j = s0j.wrapping_add(s1j);
l5j = s0j;
pc = 13; continue 'run;
}
83 => {
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/NoSuchElementException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/NoSuchElementException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/DiscreteDomain",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "integers", descriptor: "()Lcom/google/common/collect/DiscreteDomain;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/DiscreteDomain<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "longs", descriptor: "()Lcom/google/common/collect/DiscreteDomain;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/DiscreteDomain<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "bigIntegers", descriptor: "()Lcom/google/common/collect/DiscreteDomain;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("()Lcom/google/common/collect/DiscreteDomain<Ljava/math/BigInteger;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Z)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "offset", descriptor: "(Ljava/lang/Comparable;J)Ljava/lang/Comparable;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(TC;J)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "next", descriptor: "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TC;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "previous", descriptor: "(Ljava/lang/Comparable;)Ljava/lang/Comparable;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TC;)TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "distance", descriptor: "(Ljava/lang/Comparable;Ljava/lang/Comparable;)J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TC;TC;)J"), annotations: &[] }, default: None },
        MethodInfo { name: "minValue", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "maxValue", descriptor: "()Ljava/lang/Comparable;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TC;"), annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(ZLcom/google/common/collect/DiscreteDomain$1;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "supportsFastOffset", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x10, signature: None, annotations: &[] } }],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x421, signature: Some("<C::Ljava/lang/Comparable;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
