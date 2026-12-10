#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m15, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectSpliterators$ArraySpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3i = l1i;
s4i = l2i;
s5i = l3i;
rt.enter(crate::m11_library_fastutil::c10662::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i), Value::I(s5i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectSpliterators$SpliteratorFromIterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s3j = l1j;
s4i = l3i;
rt.enter(crate::m11_library_fastutil::c10670::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/ObjectSpliterators$EmptySpliterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c10665::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/objects/ObjectSpliterators", "EMPTY_SPLITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectSpliterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptySpliterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Object;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;Ljava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([Ljava/lang/Object;II)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;II)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([Ljava/lang/Object;III)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;III)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([Ljava/lang/Object;IIILjava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IIILjava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([Ljava/lang/Object;IILjava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;IILjava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([Ljava/lang/Object;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([TK;Ljava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asObjectSpliterator", descriptor: "(Ljava/util/Spliterator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Spliterator<TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asObjectSpliterator", descriptor: "(Ljava/util/Spliterator;Ljava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Spliterator<TK;>;Ljava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Ljava/util/Spliterator;Ljava/util/function/Predicate;Ljava/util/function/Consumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Ljava/util/Spliterator<TK;>;Ljava/util/function/Predicate<-TK;>;Ljava/util/function/Consumer<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;II)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>([Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<+TK;>;II)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSpliterator", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;JI)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;JI)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSorted", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;JILjava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;JILjava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;I)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;I)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSortedUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectIterator;ILjava/util/Comparator;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectIterator<+TK;>;ILjava/util/Comparator<-TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asIterator", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;)Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<+TK;>;)Lit/unimi/dsi/fastutil/objects/ObjectIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$0", descriptor: "(Ljava/util/function/Predicate;Ljava/util/function/Consumer;Ljava/lang/Object;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BASE_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "COLLECTION_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LIST_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(16464)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(65)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(20)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(85)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SPLITERATOR", descriptor: "Lit/unimi/dsi/fastutil/objects/ObjectSpliterators$EmptySpliterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
