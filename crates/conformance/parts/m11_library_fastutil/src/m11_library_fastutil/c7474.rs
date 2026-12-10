#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("it/unimi/dsi/fastutil/ints/IntSets", "EMPTY_SET", "Lit/unimi/dsi/fastutil/ints/IntSets$EmptySet;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntSets$UnmodifiableSet")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
rt.enter(crate::m11_library_fastutil::c7473::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntSets$EmptySet")?;
s1a = s0a.clone(); 
rt.enter(crate::m11_library_fastutil::c7470::m0, &[Value::R(s1a.clone())])?;
rt.put_static("it/unimi/dsi/fastutil/ints/IntSets", "EMPTY_SET", Value::R(s0a.clone()))?;
s0a = rt.new_object("it/unimi/dsi/fastutil/ints/IntArraySet")?;
s1a = s0a.clone(); 
s2a = rt.get_static("it/unimi/dsi/fastutil/ints/IntArrays", "EMPTY_ARRAY", "[I")?.r();
rt.enter(crate::m11_library_fastutil::c7302::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
s0a = rt.init("it/unimi/dsi/fastutil/ints/IntSets").and_then(|()| rt.enter(crate::m11_library_fastutil::c7474::m6, &[Value::R(s0a.clone())]))?.r();
rt.put_static("it/unimi/dsi/fastutil/ints/IntSets", "UNMODIFIABLE_EMPTY_SET", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/ints/IntSets",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "emptySet", descriptor: "()Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(I)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "singleton", descriptor: "(Ljava/lang/Integer;)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntSet;)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "synchronize", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntSet;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unmodifiable", descriptor: "(Lit/unimi/dsi/fastutil/ints/IntSet;)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fromTo", descriptor: "(II)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "from", descriptor: "(I)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "to", descriptor: "(I)Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "ARRAY_SET_CUTOFF", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x18, signature: None, annotations: &[] } }, FieldInfo { name: "EMPTY_SET", descriptor: "Lit/unimi/dsi/fastutil/ints/IntSets$EmptySet;", is_static: true, constant: None, meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "UNMODIFIABLE_EMPTY_SET", descriptor: "Lit/unimi/dsi/fastutil/ints/IntSet;", is_static: true, constant: None, meta: Meta { access: 0x18, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x31, signature: None, annotations: &[] },
    record: &[],
};
