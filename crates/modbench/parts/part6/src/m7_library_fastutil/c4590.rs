#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$FloatSpliteratorWrapper")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m7_library_fastutil::c4577::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.new_object("it/unimi/dsi/fastutil/doubles/DoubleSpliterators$EmptySpliterator")?;
s1a = s0a.clone(); 
rt.enter(crate::m7_library_fastutil::c4576::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/doubles/DoubleSpliterators", "EMPTY_SPLITERATOR", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/doubles/DoubleSpliterators",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(D)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(DLit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([DII)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([D)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "([DIII)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([DIIILit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([DIILit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrapPreSorted", descriptor: "([DLit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asDoubleSpliterator", descriptor: "(Ljava/util/Spliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asDoubleSpliterator", descriptor: "(Ljava/util/Spliterator;Lit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "onEachMatching", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;Ljava/util/function/DoublePredicate;Ljava/util/function/DoubleConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;II)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliterator", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleIterator;JI)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSorted", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleIterator;JILit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleIterator;I)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asSpliteratorFromSortedUnknownSize", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleIterator;ILit/unimi/dsi/fastutil/doubles/DoubleComparator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asIterator", descriptor: "(Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleIterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/bytes/ByteSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/shorts/ShortSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/chars/CharSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "wrap", descriptor: "(Lit/unimi/dsi/fastutil/floats/FloatSpliterator;)Lit/unimi/dsi/fastutil/doubles/DoubleSpliterator;", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$onEachMatching$0", descriptor: "(Ljava/util/function/DoublePredicate;Ljava/util/function/DoubleConsumer;D)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "BASE_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(256)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "COLLECTION_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(320)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "LIST_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(16720)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(321)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(20)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "SORTED_SET_SPLITERATOR_CHARACTERISTICS", descriptor: "I", is_static: true, constant: Some(Constant::Int(341)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SPLITERATOR", descriptor: "Lit/unimi/dsi/fastutil/doubles/DoubleSpliterators$EmptySpliterator;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
