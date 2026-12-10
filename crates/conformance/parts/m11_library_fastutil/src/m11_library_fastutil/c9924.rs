#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3i = args.get(3).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "this$1", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = l2i;
s2i = l3i;
rt.enter(crate::m11_library_fastutil::c7491::m0, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 16720i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1i = l1i;
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;", &s2a)?.r();
s3i = l1i;
s4i = l2i;
rt.enter(crate::m11_library_fastutil::c9924::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut s5i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "this$1", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "size", "I", &s0a)?.i();
l3i = s0i;
pc = 22; continue 'run;
}
22 => {
s0a = l0a.clone();
s0i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "pos", "I", &s0a)?.i();
s1i = l3i;
if s0i >= s1i { pc = 52; continue 'run; }
pc = 30; continue 'run;
}
30 => {
s0a = l1a.clone();
s1a = l2a.clone();
s2a = l0a.clone();
s3a = s2a.clone(); 
s3i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "pos", "I", &s3a)?.i();
s4i = s3i; s3a = s2a.clone(); s2i = s4i; 
s5i = 1i32;
s4i = s4i.wrapping_add(s5i);
rt.put_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "pos", &s3a, Value::I(s4i))?;
s1i = rt.array_load(&s1a, s2i)?.i();
rt.invoke(Call::Interface, "java/util/function/IntConsumer", "accept", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 22; continue 'run;
}
52 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2i = l2i;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "makeForSplit", "(II)Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator;", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "java/util/function/IntConsumer")?;
rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator", "forEachRemaining", "(Ljava/util/function/IntConsumer;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator",
    super_name: "it/unimi/dsi/fastutil/ints/IntSpliterators$EarlyBindingSizeIndexBasedSpliterator",
    interfaces: &["it/unimi/dsi/fastutil/ints/IntSpliterator"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;II)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "characteristics", descriptor: "()I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)I", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "(II)Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection$ValuesSpliterator;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x14, signature: Some("(II)Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap<TK;>.ValuesCollection.ValuesSpliterator;"), annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/util/function/IntConsumer;)V", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "makeForSplit", descriptor: "(II)Lit/unimi/dsi/fastutil/ints/IntSpliterator;", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forEachRemaining", descriptor: "(Ljava/lang/Object;)V", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "this$1", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap$ValuesCollection;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
