#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/floats/FloatArrays").and_then(|()| rt.enter(crate::m7_library_fastutil::c5853::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatSpliterators$ArraySpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
s5i = l3i;
rt.enter(crate::m7_library_fastutil::c6026::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1j: i64 = 0i64;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3j: i64 = 0i64;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1j = args.get(1).map_or(0i64, |value| value.j());
    l3i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3j = l1j;
s4i = l3i;
rt.enter(crate::m7_library_fastutil::c6039::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatSpliterators$SpliteratorFromIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m7_library_fastutil::c6039::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m27(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/floats/FloatSpliterators$EmptySpliterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m7_library_fastutil::c6031::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/floats/FloatSpliterators", "EMPTY_SPLITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/floats/FloatSpliterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(F)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(FLit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([FII)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([F)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([FIII)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([FIIILit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([FIILit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([FLit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFloatSpliterator", descriptor: "(Ljava/util/Spliterator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFloatSpliterator", descriptor: "(Ljava/util/Spliterator;Lit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "narrow", descriptor: "(Ljava/util/Spliterator$OfDouble;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "widen", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;Lit/unimi/dsi/fastutil/floats/FloatPredicate;Lit/unimi/dsi/fastutil/floats/FloatConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;Ljava/util/function/DoublePredicate;Ljava/util/function/DoubleConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/floats/FloatSpliterator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/floats/FloatSpliterator;II)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliterator", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;JI)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSorted", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;JILit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;I)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSortedUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatIterator;ILit/unimi/dsi/fastutil/floats/FloatComparator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asIterator", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;)Lit/unimi/dsi/fastutil/floats/FloatIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteSpliterator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/shorts/ShortSpliterator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;)Lit/unimi/dsi/fastutil/floats/FloatSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$1", descriptor: "(Ljava/util/function/DoublePredicate;Ljava/util/function/DoubleConsumer;F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$0", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatPredicate;Lit/unimi/dsi/fastutil/floats/FloatConsumer;F)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m27 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BASE_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(256)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "COLLECTION_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(320)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LIST_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(16720)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(321)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(20)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(341)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SPLITERATOR", descriptor: "Lit/unimi/dsi/fastutil/floats/FloatSpliterators$EmptySpliterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
