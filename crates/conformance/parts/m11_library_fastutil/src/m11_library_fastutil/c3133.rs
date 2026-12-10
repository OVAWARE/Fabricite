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
rt.init("it/unimi/dsi/fastutil/chars/CharArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c2948::m14, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharSpliterators$ArraySpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
s5i = l3i;
rt.enter(crate::m11_library_fastutil::c3118::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharSpliterators$SpliteratorFromIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
rt.enter(crate::m11_library_fastutil::c3129::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharSpliterators$EmptySpliterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c3121::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/chars/CharSpliterators", "EMPTY_SPLITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/chars/CharSpliterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(C)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(CLit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([CII)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([C)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([CIII)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([CIIILit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asCharSpliterator", descriptor: "(Ljava/util/Spliterator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asCharSpliterator", descriptor: "(Ljava/util/Spliterator;Lit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "narrow", descriptor: "(Ljava/util/Spliterator$OfInt;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "widen", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;)Lit/unimi/dsi/fastutil/ints/IntSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;Lit/unimi/dsi/fastutil/chars/CharPredicate;Lit/unimi/dsi/fastutil/chars/CharConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;Ljava/util/function/IntPredicate;Ljava/util/function/IntConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromTo", descriptor: "(CC)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/chars/CharSpliterator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/chars/CharSpliterator;II)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliterator", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharIterator;JI)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSorted", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharIterator;JILit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharIterator;I)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSortedUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharIterator;ILit/unimi/dsi/fastutil/chars/CharComparator;)Lit/unimi/dsi/fastutil/chars/CharSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asIterator", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;)Lit/unimi/dsi/fastutil/chars/CharIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$1", descriptor: "(Ljava/util/function/IntPredicate;Ljava/util/function/IntConsumer;C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$0", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharPredicate;Lit/unimi/dsi/fastutil/chars/CharConsumer;C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BASE_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(256)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "COLLECTION_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(320)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LIST_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(16720)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(321)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(20)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(341)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SPLITERATOR", descriptor: "Lit/unimi/dsi/fastutil/chars/CharSpliterators$EmptySpliterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
