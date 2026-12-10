#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2f: f32 = 0f32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l3i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("The maximum number of elements ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l3i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l2i;
if s0i < 0 { pc = 48; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0i = l2i;
s1i = l3i;
s0i = s0i.wrapping_add(s1i);
s1a = l1a.clone();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 56; continue 'run; }
pc = 48; continue 'run;
}
48 => {
s0a = rt.new_object("java/lang/IllegalArgumentException")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/IllegalArgumentException", "<init>", "()V", &[Value::R(s1a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0i = l3i;
l4i = s0i;
pc = 59; continue 'run;
}
59 => {
s0i = l4i;
l4i = l4i.wrapping_add(-1i32);
if s0i == 0 { pc = 91; continue 'run; }
pc = 67; continue 'run;
}
67 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 91; continue 'run; }
pc = 76; continue 'run;
}
76 => {
s0a = l1a.clone();
s1i = l2i;
l2i = l2i.wrapping_add(1i32);
s2a = l0a.clone();
s2f = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/floats/FloatIterator", "nextFloat", "()F", &[Value::R(s2a.clone())])?.f();
rt.array_store(&s0a, s1i, Value::F(s2f))?;
pc = 59; continue 'run;
}
91 => {
s0i = l3i;
s1i = l4i;
s0i = s0i.wrapping_sub(s1i);
s1i = 1i32;
s0i = s0i.wrapping_sub(s1i);
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = 0i32;
s3a = l1a.clone();
s3i = rt.array_length(&s3a)?;
s0i = rt.init("it/unimi/dsi/fastutil/floats/FloatIterators").and_then(|()| rt.enter(crate::m7_library_fastutil::c5959::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i)]))?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "it/unimi/dsi/fastutil/floats/FloatIterator"));
if s0i == 0 { pc = 12; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "it/unimi/dsi/fastutil/floats/FloatIterator")?;
return Ok(Value::R(s0a.clone()));
}
12 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatIterators$IteratorWrapper")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c5951::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m37(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatIterators$EmptyIterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m7_library_fastutil::c5949::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatIterators", "EMPTY_ITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatIterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(F)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([FII)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([F)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;[FII)I", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;[F)I", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;I)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;[[FJJ)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;[[F)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatCollection;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapBig", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;J)[[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapBig", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)[[F", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatCollection;)J", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatCollection;I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatCollection;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;I)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "pour", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)Lit/unimi/dsi/fastutil/floats/FloatList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFloatIterator", descriptor: "(Ljava/util/Iterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "narrow", descriptor: "(Ljava/util/PrimitiveIterator$OfDouble;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "uncheckedNarrow", descriptor: "(Ljava/util/PrimitiveIterator$OfDouble;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "widen", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)Lit/unimi/dsi/fastutil/doubles/DoubleIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFloatIterator", descriptor: "(Ljava/util/ListIterator;)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "any", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatPredicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "any", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Ljava/util/function/DoublePredicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "all", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatPredicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "all", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Ljava/util/function/DoublePredicate;)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Lit/unimi/dsi/fastutil/floats/FloatPredicate;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "indexOf", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;Ljava/util/function/DoublePredicate;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/floats/FloatIterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/floats/FloatIterator;II)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatBidirectionalIterator;)Lit/unimi/dsi/fastutil/floats/FloatBidirectionalIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatListIterator;)Lit/unimi/dsi/fastutil/floats/FloatListIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteIterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/shorts/ShortIterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharIterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m37 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ITERATOR", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatIterators$EmptyIterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
