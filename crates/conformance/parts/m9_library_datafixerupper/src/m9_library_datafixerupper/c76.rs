#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/mojang/serialization/DynamicLike", "ops", &s0a, Value::R(s1a.clone()))?;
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
s0a = rt.get_field("com/mojang/serialization/DynamicLike", "ops", "Lcom/mojang/serialization/DynamicOps;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/serialization/DynamicLike",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lcom/mojang/serialization/DynamicOps;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lcom/mojang/serialization/DynamicOps<TT;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "getOps", descriptor: "()Lcom/mojang/serialization/DynamicOps;", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asNumber", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asString", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asBoolean", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lcom/mojang/serialization/Dynamic<TT;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMapOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/Stream<Lcom/mojang/datafixers/util/Pair<Lcom/mojang/serialization/Dynamic<TT;>;Lcom/mojang/serialization/Dynamic<TT;>;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asByteBufferOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/nio/ByteBuffer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asIntStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/IntStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asLongStreamOpt", descriptor: "()Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lcom/mojang/serialization/DataResult<Ljava/util/stream/LongStream;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/OptionalDynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/OptionalDynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getGeneric", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getElement", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getElementGeneric", descriptor: "(Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(TT;)Lcom/mojang/serialization/DataResult<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "decode", descriptor: "(Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<+TA;>;)Lcom/mojang/serialization/DataResult<Lcom/mojang/datafixers/util/Pair<TA;TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asListOpt", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TU;>;)Lcom/mojang/serialization/DataResult<Ljava/util/List<TU;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMapOpt", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TK;>;Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TV;>;)Lcom/mojang/serialization/DataResult<Ljava/util/Map<TK;TV;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "read", descriptor: "(Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<A:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<+TA;>;)Lcom/mojang/serialization/DataResult<TA;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readList", descriptor: "(Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<TE;>;)Lcom/mojang/serialization/DataResult<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readList", descriptor: "(Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<E:Ljava/lang/Object;>(Ljava/util/function/Function<-Lcom/mojang/serialization/Dynamic<*>;+Lcom/mojang/serialization/DataResult<+TE;>;>;)Lcom/mojang/serialization/DataResult<Ljava/util/List<TE;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readMap", descriptor: "(Lcom/mojang/serialization/Decoder;Lcom/mojang/serialization/Decoder;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<TK;>;Lcom/mojang/serialization/Decoder<TV;>;)Lcom/mojang/serialization/DataResult<Ljava/util/List<Lcom/mojang/datafixers/util/Pair<TK;TV;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readMap", descriptor: "(Lcom/mojang/serialization/Decoder;Ljava/util/function/Function;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Lcom/mojang/serialization/Decoder<TK;>;Ljava/util/function/Function<TK;Lcom/mojang/serialization/Decoder<TV;>;>;)Lcom/mojang/serialization/DataResult<Ljava/util/List<Lcom/mojang/datafixers/util/Pair<TK;TV;>;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "readMap", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/datafixers/util/Function3;)Lcom/mojang/serialization/DataResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<R:Ljava/lang/Object;>(Lcom/mojang/serialization/DataResult<TR;>;Lcom/mojang/datafixers/util/Function3<TR;Lcom/mojang/serialization/Dynamic<TT;>;Lcom/mojang/serialization/Dynamic<TT;>;Lcom/mojang/serialization/DataResult<TR;>;>;)Lcom/mojang/serialization/DataResult<TR;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asNumber", descriptor: "(Ljava/lang/Number;)Ljava/lang/Number;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asInt", descriptor: "(I)I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asLong", descriptor: "(J)J", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asFloat", descriptor: "(F)F", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asDouble", descriptor: "(D)D", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asByte", descriptor: "(B)B", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asShort", descriptor: "(S)S", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asBoolean", descriptor: "(Z)Z", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asString", descriptor: "(Ljava/lang/String;)Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asStream", descriptor: "()Ljava/util/stream/Stream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/stream/Stream<Lcom/mojang/serialization/Dynamic<TT;>;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asByteBuffer", descriptor: "()Ljava/nio/ByteBuffer;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asIntStream", descriptor: "()Ljava/util/stream/IntStream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asLongStream", descriptor: "()Ljava/util/stream/LongStream;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "(Ljava/util/function/Function;)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<U:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TU;>;)Ljava/util/List<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asMap", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;)Ljava/util/Map;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TK;>;Ljava/util/function/Function<Lcom/mojang/serialization/Dynamic<TT;>;TV;>;)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getElement", descriptor: "(Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "getElementGeneric", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(TT;TT;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyList", descriptor: "()Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "emptyMap", descriptor: "()Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createNumeric", descriptor: "(Ljava/lang/Number;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/Number;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createByte", descriptor: "(B)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(B)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createShort", descriptor: "(S)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(S)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createInt", descriptor: "(I)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createLong", descriptor: "(J)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(J)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createFloat", descriptor: "(F)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(F)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createDouble", descriptor: "(D)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(D)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createBoolean", descriptor: "(Z)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Z)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createString", descriptor: "(Ljava/lang/String;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/lang/String;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createList", descriptor: "(Ljava/util/stream/Stream;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/Stream<+Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createMap", descriptor: "(Ljava/util/Map;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Map<+Lcom/mojang/serialization/Dynamic<*>;+Lcom/mojang/serialization/Dynamic<*>;>;)Lcom/mojang/serialization/Dynamic<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createByteList", descriptor: "(Ljava/nio/ByteBuffer;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/nio/ByteBuffer;)Lcom/mojang/serialization/Dynamic<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createIntList", descriptor: "(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/IntStream;)Lcom/mojang/serialization/Dynamic<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "createLongList", descriptor: "(Ljava/util/stream/LongStream;)Lcom/mojang/serialization/Dynamic;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/stream/LongStream;)Lcom/mojang/serialization/Dynamic<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$createList$24", descriptor: "(Lcom/mojang/serialization/Dynamic;)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1002, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asByteBuffer$23", descriptor: "()Ljava/nio/ByteBuffer;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$22", descriptor: "(Lcom/mojang/serialization/DataResult;Lcom/mojang/datafixers/util/Function3;Ljava/util/stream/Stream;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$21", descriptor: "(Ljava/util/concurrent/atomic/AtomicReference;Lcom/mojang/datafixers/util/Function3;Lcom/mojang/datafixers/util/Pair;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$20", descriptor: "(Lcom/mojang/datafixers/util/Function3;Lcom/mojang/datafixers/util/Pair;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$19", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$18", descriptor: "(Lcom/mojang/serialization/Decoder;Ljava/util/function/Function;Ljava/util/stream/Stream;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$17", descriptor: "(Lcom/mojang/serialization/Decoder;Ljava/util/function/Function;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$16", descriptor: "(Lcom/mojang/datafixers/util/Pair;Ljava/util/function/Function;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$15", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$14", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$13", descriptor: "(Lcom/mojang/serialization/Decoder;Lcom/mojang/serialization/Decoder;Ljava/util/stream/Stream;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$12", descriptor: "(Lcom/mojang/serialization/Decoder;Lcom/mojang/serialization/Decoder;Lcom/mojang/datafixers/util/Pair;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$11", descriptor: "(Lcom/mojang/datafixers/util/Pair;Lcom/mojang/serialization/Decoder;Ljava/lang/Object;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readMap$10", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lcom/mojang/datafixers/util/Pair;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$9", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$8", descriptor: "(Ljava/util/function/Function;Ljava/util/stream/Stream;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$7", descriptor: "(Lcom/mojang/serialization/DataResult;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$6", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$5", descriptor: "(Ljava/util/List;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$4", descriptor: "(Lcom/mojang/serialization/Decoder;Ljava/util/stream/Stream;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$readList$3", descriptor: "(Lcom/mojang/serialization/Decoder;Lcom/mojang/serialization/Dynamic;)Lcom/mojang/serialization/DataResult;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asMapOpt$2", descriptor: "(Ljava/util/function/Function;Ljava/util/function/Function;Ljava/util/stream/Stream;)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asMapOpt$1", descriptor: "(Lcom/google/common/collect/ImmutableMap$Builder;Ljava/util/function/Function;Ljava/util/function/Function;Lcom/mojang/datafixers/util/Pair;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asListOpt$0", descriptor: "(Ljava/util/function/Function;Ljava/util/stream/Stream;)Ljava/util/List;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ops", descriptor: "Lcom/mojang/serialization/DynamicOps;", is_static: false, constant: None, meta: Meta { access: 0x14, signature: Some("Lcom/mojang/serialization/DynamicOps<TT;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x421, signature: Some("<T:Ljava/lang/Object;>Ljava/lang/Object;"), annotations: &[] },
    record: &[],
};
