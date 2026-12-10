#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.make_lambda("java/util/function/UnaryOperator", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m5_library_datafixerupper::c482::m15, descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true }, vec![Value::R(s0a.clone())]);
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.invoke(Call::Interface, "java/util/function/Consumer", "accept", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l1a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 32i32;
s0a = rt.new_array(b'I', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 0i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 1i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 28i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 2i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3i = 29i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3i = 14i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3i = 24i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3i = 3i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3i = 30i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3i = 22i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3i = 20i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3i = 15i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3i = 25i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3i = 17i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3i = 4i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3i = 8i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3i = 31i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 17i32;
s3i = 27i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 18i32;
s3i = 13i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 19i32;
s3i = 23i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 20i32;
s3i = 21i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 21i32;
s3i = 19i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 22i32;
s3i = 16i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 23i32;
s3i = 7i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 24i32;
s3i = 26i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 25i32;
s3i = 12i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 26i32;
s3i = 18i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 27i32;
s3i = 6i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 28i32;
s3i = 11i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 29i32;
s3i = 5i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 30i32;
s3i = 10i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 31i32;
s3i = 9i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("com/mojang/datafixers/DataFixUtils", "MULTIPLY_DE_BRUIJN_BIT_POSITION", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/mojang/datafixers/DataFixUtils",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "smallestEncompassingPowerOfTwo", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "isPowerOfTwo", descriptor: "(I)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ceillog2", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "make", descriptor: "(Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Supplier<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "make", descriptor: "(Ljava/lang/Object;Ljava/util/function/Consumer;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(TT;Ljava/util/function/Consumer<TT;>;)TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElse", descriptor: "(Ljava/util/Optional;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U:Ljava/lang/Object;>(Ljava/util/Optional<+TU;>;TU;)TU;"), annotations: &[] }, default: None },
        MethodInfo { name: "orElseGet", descriptor: "(Ljava/util/Optional;Ljava/util/function/Supplier;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U:Ljava/lang/Object;>(Ljava/util/Optional<+TU;>;Ljava/util/function/Supplier<+TU;>;)TU;"), annotations: &[] }, default: None },
        MethodInfo { name: "or", descriptor: "(Ljava/util/Optional;Ljava/util/function/Supplier;)Ljava/util/Optional;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<U:Ljava/lang/Object;>(Ljava/util/Optional<+TU;>;Ljava/util/function/Supplier<+Ljava/util/Optional<+TU;>;>;)Ljava/util/Optional<TU;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "toArray", descriptor: "(Ljava/nio/ByteBuffer;)[B", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeKey", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeKey", descriptor: "(II)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getVersion", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getSubVersion", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "consumerToFunction", descriptor: "(Ljava/util/function/Consumer;)Ljava/util/function/UnaryOperator;", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("<T:Ljava/lang/Object;>(Ljava/util/function/Consumer<TT;>;)Ljava/util/function/UnaryOperator<TT;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$consumerToFunction$2", descriptor: "(Ljava/util/function/Consumer;Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$or$1", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$or$0", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "MULTIPLY_DE_BRUIJN_BIT_POSITION", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x21, signature: None, annotations: &[] },
    record: &[],
};
