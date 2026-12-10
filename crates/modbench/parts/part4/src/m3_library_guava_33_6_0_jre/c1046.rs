#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Collection"));
if s0i == 0 { pc = 19; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Collection")?;
s0a = rt.invoke(Call::Interface, "java/util/Collection", "stream", "()Ljava/util/stream/Stream;", &[Value::R(s0a.clone())])?.r();
pc = 29; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/Iterable", "spliterator", "()Ljava/util/Spliterator;", &[Value::R(s0a.clone())])?.r();
s1i = 0i32;
s0a = rt.invoke(Call::Static, "java/util/stream/StreamSupport", "stream", "(Ljava/util/Spliterator;Z)Ljava/util/stream/Stream;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
pc = 29; continue 'run;
}
29 => {
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Streams",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "stream", descriptor: "(Ljava/lang/Iterable;)Ljava/util/stream/Stream;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/lang/Iterable<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/Collection;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Collection<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/Iterator;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Iterator<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Lcom/google/common/base/Optional;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Lcom/google/common/base/Optional<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/Optional;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/Optional<TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/OptionalInt;)Ljava/util/stream/IntStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/OptionalLong;)Ljava/util/stream/LongStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stream", descriptor: "(Ljava/util/OptionalDouble;)Ljava/util/stream/DoubleStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "closeAll", descriptor: "([Ljava/util/stream/BaseStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: Some("([Ljava/util/stream/BaseStream<**>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/util/stream/Stream;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<T:Ljava/lang/Object;>([Ljava/util/stream/Stream<+TT;>;)Ljava/util/stream/Stream<TT;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/util/stream/IntStream;)Ljava/util/stream/IntStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/util/stream/LongStream;)Ljava/util/stream/LongStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "concat", descriptor: "([Ljava/util/stream/DoubleStream;)Ljava/util/stream/DoubleStream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "zip", descriptor: "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;Ljava/util/function/BiFunction;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/stream/Stream<TA;>;Ljava/util/stream/Stream<TB;>;Ljava/util/function/BiFunction<-TA;-TB;TR;>;)Ljava/util/stream/Stream<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachPair", descriptor: "(Ljava/util/stream/Stream;Ljava/util/stream/Stream;Ljava/util/function/BiConsumer;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<A:Ljava/lang/Object;B:Ljava/lang/Object;>(Ljava/util/stream/Stream<TA;>;Ljava/util/stream/Stream<TB;>;Ljava/util/function/BiConsumer<-TA;-TB;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "mapWithIndex", descriptor: "(Ljava/util/stream/Stream;Lcom/google/common/collect/Streams$FunctionWithIndex;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;R:Ljava/lang/Object;>(Ljava/util/stream/Stream<TT;>;Lcom/google/common/collect/Streams$FunctionWithIndex<-TT;+TR;>;)Ljava/util/stream/Stream<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapWithIndex", descriptor: "(Ljava/util/stream/IntStream;Lcom/google/common/collect/Streams$IntFunctionWithIndex;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<R:Ljava/lang/Object;>(Ljava/util/stream/IntStream;Lcom/google/common/collect/Streams$IntFunctionWithIndex<TR;>;)Ljava/util/stream/Stream<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapWithIndex", descriptor: "(Ljava/util/stream/LongStream;Lcom/google/common/collect/Streams$LongFunctionWithIndex;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<R:Ljava/lang/Object;>(Ljava/util/stream/LongStream;Lcom/google/common/collect/Streams$LongFunctionWithIndex<TR;>;)Ljava/util/stream/Stream<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "mapWithIndex", descriptor: "(Ljava/util/stream/DoubleStream;Lcom/google/common/collect/Streams$DoubleFunctionWithIndex;)Ljava/util/stream/Stream;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<R:Ljava/lang/Object;>(Ljava/util/stream/DoubleStream;Lcom/google/common/collect/Streams$DoubleFunctionWithIndex<TR;>;)Ljava/util/stream/Stream<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "findLast", descriptor: "(Ljava/util/stream/Stream;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/stream/Stream<TT;>;)Ljava/util/Optional<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "findLast", descriptor: "(Ljava/util/stream/IntStream;)Ljava/util/OptionalInt;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findLast", descriptor: "(Ljava/util/stream/LongStream;)Ljava/util/OptionalLong;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "findLast", descriptor: "(Ljava/util/stream/DoubleStream;)Ljava/util/OptionalDouble;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$forEachPair$0", descriptor: "(Ljava/util/function/BiConsumer;Lcom/google/common/collect/Streams$TemporaryPair;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$7", descriptor: "([Ljava/util/stream/DoubleStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$6", descriptor: "(Ljava/util/Spliterator$OfDouble;)Ljava/util/Spliterator$OfDouble;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$5", descriptor: "([Ljava/util/stream/LongStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$4", descriptor: "(Ljava/util/Spliterator$OfLong;)Ljava/util/Spliterator$OfLong;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$3", descriptor: "([Ljava/util/stream/IntStream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$2", descriptor: "(Ljava/util/Spliterator$OfInt;)Ljava/util/Spliterator$OfInt;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$1", descriptor: "([Ljava/util/stream/Stream;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$concat$0", descriptor: "(Ljava/util/Spliterator;)Ljava/util/Spliterator;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
