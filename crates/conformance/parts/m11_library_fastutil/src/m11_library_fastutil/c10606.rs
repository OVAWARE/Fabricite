#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = 0i32;
s2a = l1a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "setElements", "(I[Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4a: Ref = None;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s3i = 0i32;
s4a = l2a.clone();
s4i = rt.array_length(&s4a)?;
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "setElements", "(I[Ljava/lang/Object;II)V", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone()), Value::I(s3i), Value::I(s4i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut l3i: i32 = 0i32;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut s4i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
    l3i = args.get(3).map_or(0i32, |value| value.i());
    l4i = args.get(4).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l1i;
if s0i >= 0 { pc = 36; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is negative"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
36 => {
s0i = l1i;
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 92; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
92 => {
s0a = l2a.clone();
s1i = l3i;
s2i = l4i;
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m15, &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)]))?;
s0i = l1i;
s1i = l4i;
s0i = s0i.wrapping_add(s1i);
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "size", "()I", &[Value::R(s1a.clone())])?.i();
if s0i <= s1i { pc = 161; continue 'run; }
pc = 112; continue 'run;
}
112 => {
s0a = rt.new_object("java/lang/IndexOutOfBoundsException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("End index ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s4i = l4i;
s3i = s3i.wrapping_add(s4i);
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(") is greater than list size ("));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l0a.clone();
s3i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "size", "()I", &[Value::R(s3a.clone())])?.i();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(")"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/lang/IndexOutOfBoundsException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
161 => {
s0a = l0a.clone();
s1i = l1i;
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "listIterator", "(I)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
l5a = s0a.take();
s0i = 0i32;
l6i = s0i;
pc = 173; continue 'run;
}
173 => {
s0i = l6i;
s1i = l4i;
if s0i >= s1i { pc = 207; continue 'run; }
pc = 180; continue 'run;
}
180 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectListIterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = l5a.clone();
s1a = l2a.clone();
s2i = l3i;
s3i = l6i;
l6i = l6i.wrapping_add(1i32);
s2i = s2i.wrapping_add(s3i);
s1a = rt.array_load(&s1a, s2i)?.r();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectListIterator", "set", "(Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 173; continue 'run;
}
207 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1i = l1i;
s2a = l2a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "addAll", "(ILjava/util/Collection;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l0a.clone();
s1i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "size", "()I", &[Value::R(s1a.clone())])?.i();
s2a = l1a.clone();
s0i = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "addAll", "(ILit/unimi/dsi/fastutil/objects/ObjectList;)Z", &[Value::R(s0a.clone()), Value::I(s1i), Value::R(s2a.clone())])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m61, &[Value::R(s0a.clone())]))?;
pc = 23; continue 'run;
}
18 => {
s0a = l2a.clone();
s1a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m63, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "setElements", "([Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "toArray", "()[Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l1a.clone();
if s0a.is_some() { pc = 18; continue 'run; }
pc = 11; continue 'run;
}
11 => {
s0a = l2a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m51, &[Value::R(s0a.clone())]))?;
pc = 23; continue 'run;
}
18 => {
s0a = l2a.clone();
s1a = l1a.clone();
rt.init("it/unimi/dsi/fastutil/objects/ObjectArrays").and_then(|()| rt.enter(crate::m11_library_fastutil::c10508::m53, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 23; continue 'run;
}
23 => {
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "it/unimi/dsi/fastutil/objects/ObjectList", "setElements", "([Ljava/lang/Object;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/ObjectList",
    super_name: "java/lang/Object",
    interfaces: &["java/util/List", "java/lang/Comparable", "it/unimi/dsi/fastutil/objects/ObjectCollection"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectSpliterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Lit/unimi/dsi/fastutil/objects/ObjectListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(I)Lit/unimi/dsi/fastutil/objects/ObjectListIterator<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(II)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "(I)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getElements", descriptor: "(I[Ljava/lang/Object;II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "removeElements", descriptor: "(II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[Ljava/lang/Object;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(I[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addElements", descriptor: "(I[Ljava/lang/Object;II)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("(I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "([Ljava/lang/Object;)V", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("([TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[Ljava/lang/Object;)V", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I[TK;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "setElements", descriptor: "(I[Ljava/lang/Object;II)V", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I[TK;II)V"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(ILit/unimi/dsi/fastutil/objects/ObjectList;)Z", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(ILit/unimi/dsi/fastutil/objects/ObjectList<+TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "addAll", descriptor: "(Lit/unimi/dsi/fastutil/objects/ObjectList;)Z", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Lit/unimi/dsi/fastutil/objects/ObjectList<+TK;>;)Z"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>()Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: Some("<K:Ljava/lang/Object;>(TK;TK;TK;)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "([Ljava/lang/Object;)Lit/unimi/dsi/fastutil/objects/ObjectList;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: Some("<K:Ljava/lang/Object;>([TK;)Lit/unimi/dsi/fastutil/objects/ObjectList<TK;>;"), annotations: &[Annotation { descriptor: "Ljava/lang/SafeVarargs;", values: &[] }] }, default: None },
        MethodInfo { name: "sort", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "unstableSort", descriptor: "(Ljava/util/Comparator;)V", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(Ljava/util/Comparator<-TK;>;)V"), annotations: &[] }, default: None },
        MethodInfo { name: "spliterator", descriptor: "()Ljava/util/Spliterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "subList", descriptor: "(II)Ljava/util/List;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "(I)Ljava/util/ListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "listIterator", descriptor: "()Ljava/util/ListIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Lit/unimi/dsi/fastutil/objects/ObjectIterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("<K:Ljava/lang/Object;>Ljava/lang/Object;Ljava/util/List<TK;>;Ljava/lang/Comparable<Ljava/util/List<+TK;>;>;Lit/unimi/dsi/fastutil/objects/ObjectCollection<TK;>;"), annotations: &[] },
    record: &[],
};
