#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/LinkedHashMap")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "()V", &[Value::R(s1a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s3a = l3a.clone();
s3a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s3a.clone())])?.r();
s0a = rt.invoke(Call::Static, "java/util/Arrays", "copyOfRange", "([Ljava/lang/Object;IILjava/lang/Class;)[Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i), Value::R(s3a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/Platform",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "newHashMapWithExpectedSize", descriptor: "(I)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedHashMapWithExpectedSize", descriptor: "(I)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newHashSetWithExpectedSize", descriptor: "(I)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newConcurrentHashSet", descriptor: "()Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "newLinkedHashSetWithExpectedSize", descriptor: "(I)Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>(I)Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "preservesInsertionOrderOnPutsMap", descriptor: "()Ljava/util/Map;", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>()Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "preservesInsertionOrderOnPutsMapWithExpectedSize", descriptor: "(I)Ljava/util/Map;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<K:Ljava/lang/Object;V:Ljava/lang/Object;>(I)Ljava/util/Map<TK;TV;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "preservesInsertionOrderOnAddsSet", descriptor: "()Ljava/util/Set;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Object;>()Ljava/util/Set<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([Ljava/lang/Object;II[Ljava/lang/Object;)[Ljava/lang/Object;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: Some("<T:Ljava/lang/Object;>([Ljava/lang/Object;II[TT;)[TT;"), annotations: &[] }, default: None },
        MethodInfo { name: "tryWeakKeys", descriptor: "(Lcom/google/common/collect/MapMaker;)Lcom/google/common/collect/MapMaker;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getDeclaringClassOrObjectForJ2cl", descriptor: "(Ljava/lang/Enum;)Ljava/lang/Class;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: Some("<E:Ljava/lang/Enum<TE;>;>(TE;)Ljava/lang/Class<TE;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "reduceIterationsIfGwt", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reduceExponentIfGwt", descriptor: "(I)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &["Lcom/google/common/annotations/GwtCompatible;"],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
