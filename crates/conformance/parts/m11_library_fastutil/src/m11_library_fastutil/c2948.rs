#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l0a.clone();
s2i = rt.array_length(&s2a)?;
s0a = rt.init("it/unimi/dsi/fastutil/chars/CharArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c2948::m5, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3i: i32 = 0i32;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i <= s1i { pc = 45; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s0j = s0i as i64;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
s2i = 1i32;
s1i = s1i.wrapping_shr(s2i as u32);
s1j = s1i as i64;
s0j = s0j.wrapping_add(s1j);
s1j = 2147483639i64;
s0j = rt.invoke(Call::Static, "java/lang/Math", "min", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s1i = l1i;
s1j = s1i as i64;
s0j = rt.invoke(Call::Static, "java/lang/Math", "max", "(JJ)J", &[Value::J(s0j), Value::J(s1j)])?.j();
s0i = s0j as i32;
l3i = s0i;
s0i = l3i;
s0a = rt.new_array(b'C', s0i)?;
l4a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l4a.clone();
s3i = 0i32;
s4i = l2i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l4a.clone();
return Ok(Value::R(s0a.clone()));
}
45 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.array_length(&s1a)?;
if s0i < s1i { pc = 8; continue 'run; }
pc = 6; continue 'run;
}
6 => {
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
8 => {
s0i = l1i;
if s0i != 0 { pc = 18; continue 'run; }
pc = 12; continue 'run;
}
12 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/chars/CharArrays", "EMPTY_ARRAY", "[C")?.r();
pc = 21; continue 'run;
}
18 => {
s0i = l1i;
s0a = rt.new_array(b'C', s0i)?;
pc = 21; continue 'run;
}
21 => {
l2a = s0a.take();
s0a = l0a.clone();
s1i = 0i32;
s2a = l2a.clone();
s3i = 0i32;
s4i = l1i;
rt.invoke(Call::Static, "java/lang/System", "arraycopy", "(Ljava/lang/Object;ILjava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.array_length(&s0a)?;
s1i = l1i;
s2i = l2i;
rt.init("it/unimi/dsi/fastutil/Arrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c4::m2, &[Value::I(s0i), Value::I(s1i), Value::I(s2i)]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m98(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 0i32;
s0a = rt.new_array(b'C', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/chars/CharArrays", "EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0i = 0i32;
s0a = rt.new_array(b'C', s0i)?;
rt.put_static("it/unimi/dsi/fastutil/chars/CharArrays", "DEFAULT_EMPTY_ARRAY", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharArrays$Segment")?;
s1a = s0a.clone(); 
s2i = -1i32;
s3i = -1i32;
s4i = -1i32;
rt.enter(crate::m11_library_fastutil::c2947::m0, &[Value::R(s1a.clone()), Value::I(s2i), Value::I(s3i), Value::I(s4i)])?;
rt.put_static("it/unimi/dsi/fastutil/chars/CharArrays", "POISON_PILL", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/chars/CharArrays$ArrayHashStrategy")?;
s1a = s0a.clone(); 
s2a = None;
rt.enter(crate::m11_library_fastutil::c2942::m5, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/chars/CharArrays", "HASH_STRATEGY", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/chars/CharArrays",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "forceCapacity", descriptor: "([CII)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([CI)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureCapacity", descriptor: "([CII)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([CI)[C", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "grow", descriptor: "([CII)[C", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "trim", descriptor: "([CI)[C", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setLength", descriptor: "([CI)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([CII)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "([C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fill", descriptor: "([CC)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "fill", descriptor: "([CIIC)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "([C[C)Z", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "ensureFromTo", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureOffsetLength", descriptor: "([CII)V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "ensureSameLength", descriptor: "([C[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getPool", descriptor: "()Ljava/util/concurrent/ForkJoinPool;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([CIIILit/unimi/dsi/fastutil/chars/CharComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3Indirect", descriptor: "([I[CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSortIndirect", descriptor: "([I[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSortIndirect", descriptor: "([I[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stabilize", descriptor: "([I[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "med3", descriptor: "([C[CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "swap", descriptor: "([C[CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "quickSort", descriptor: "([C[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelQuickSort", descriptor: "([C[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([CII[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "mergeSort", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([CIILit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "stableSort", descriptor: "([CLit/unimi/dsi/fastutil/chars/CharComparator;)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([CIIC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([CC)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([CIICLit/unimi/dsi/fastutil/chars/CharComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "binarySearch", descriptor: "([CCLit/unimi/dsi/fastutil/chars/CharComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[CZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[CIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[CIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSortIndirect", descriptor: "([I[CZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([C[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "parallelRadixSort", descriptor: "([C[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "insertionSortIndirect", descriptor: "([I[C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[C[CZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSortIndirect", descriptor: "([I[C[CIIZ)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "selectionSort", descriptor: "([[CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[C)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "radixSort", descriptor: "([[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([CIILjava/util/Random;)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shuffle", descriptor: "([CLjava/util/Random;)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([C)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "reverse", descriptor: "([CII)[C", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$000", descriptor: "([CIIILit/unimi/dsi/fastutil/chars/CharComparator;)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$100", descriptor: "([CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$200", descriptor: "([I[CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$300", descriptor: "([C[CIII)I", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$400", descriptor: "([C[CII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "access$500", descriptor: "([C[CIII)V", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x1008, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$1", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[C[C)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSortIndirect$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[C[IZ[I)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "lambda$parallelRadixSort$0", descriptor: "(Ljava/util/concurrent/atomic/AtomicInteger;ILjava/util/concurrent/LinkedBlockingQueue;[C)Ljava/lang/Void;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m98 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "EMPTY_ARRAY", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "DEFAULT_EMPTY_ARRAY", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_QUICKSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(8192)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "QUICKSORT_MEDIAN_OF_9", descriptor: "I", is_static: true, constant: Some(Constant::Int(128)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "MERGESORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(16)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_BITS", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGIT_MASK", descriptor: "I", is_static: true, constant: Some(Constant::Int(255)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "DIGITS_PER_ELEMENT", descriptor: "I", is_static: true, constant: Some(Constant::Int(2)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIXSORT_NO_REC_SMALL", descriptor: "I", is_static: true, constant: Some(Constant::Int(64)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "PARALLEL_RADIXSORT_NO_FORK", descriptor: "I", is_static: true, constant: Some(Constant::Int(1024)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "RADIX_SORT_MIN_THRESHOLD", descriptor: "I", is_static: true, constant: Some(Constant::Int(2000)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "POISON_PILL", descriptor: "Lit/unimi/dsi/fastutil/chars/CharArrays$Segment;", is_static: true, constant: None, meta: Meta { access: 0x1c, signature: None, annotations: &[] } }, FieldInfo { name: "HASH_STRATEGY", descriptor: "Lit/unimi/dsi/fastutil/Hash$Strategy;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: Some("Lit/unimi/dsi/fastutil/Hash$Strategy<[C>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
