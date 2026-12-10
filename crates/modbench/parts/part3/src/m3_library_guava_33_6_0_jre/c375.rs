#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5j: i64 = 0i64;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5i: i32 = 0i32;
let mut s6j: i64 = 0i64;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3a = args.get(3).map_or(None, |value| value.r());
    l4i = args.get(4).map_or(0i32, |value| value.i());
    l5j = args.get(5).map_or(0i64, |value| value.j());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2a = l2a.clone();
s3a = l3a.clone();
s4a = rt.make_lambda("com/google/common/collect/CollectSpliterators$FlatMapSpliterator$Factory", "newFlatMapSpliterator", "(Ljava/util/Spliterator;Ljava/util/Spliterator;Ljava/util/function/Function;IJ)Ljava/util/Spliterator;", Target::Construct { owner: "com/google/common/collect/CollectSpliterators$FlatMapSpliteratorOfObject", descriptor: "(Ljava/util/Spliterator;Ljava/util/Spliterator;Ljava/util/function/Function;IJ)V" }, vec![]);
s5i = l4i;
s6j = l5j;
rt.enter(crate::m3_library_guava_33_6_0_jre::c371::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone()), Value::I(s5i), Value::J(s6j)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/google/common/collect/CollectSpliterators$FlatMapSpliteratorOfObject",
    super_name: "com/google/common/collect/CollectSpliterators$FlatMapSpliterator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Ljava/util/Spliterator;Ljava/util/Spliterator;Ljava/util/function/Function;IJ)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: Some("(Ljava/util/Spliterator<TOutElementT;>;Ljava/util/Spliterator<TInElementT;>;Ljava/util/function/Function<-TInElementT;Ljava/util/Spliterator<TOutElementT;>;>;IJ)V"), annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("<InElementT:Ljava/lang/Object;OutElementT:Ljava/lang/Object;>Lcom/google/common/collect/CollectSpliterators$FlatMapSpliterator<TInElementT;TOutElementT;Ljava/util/Spliterator<TOutElementT;>;>;"), annotations: &[] },
    record: &[],
};
