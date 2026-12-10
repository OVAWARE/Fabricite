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
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1i = l2i;
rt.put_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
l2i = s0i;
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0i = l2i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1i = args.get(1).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s2i = l1i;
rt.array_store(&s0a, s1i, Value::I(s2i))?;
s0a = l0a.clone();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "setValue", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "java/util/Map$Entry"));
if s0i != 0 { pc = 9; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
9 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l2a = s0a.take();
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Static, "java/util/Objects", "equals", "(Ljava/lang/Object;Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 69; continue 'run; }
pc = 38; continue 'run;
}
38 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
s1a = l2a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 69; continue 'run; }
pc = 65; continue 'run;
}
65 => {
s0i = 1i32;
pc = 70; continue 'run;
}
69 => {
s0i = 0i32;
pc = 70; continue 'run;
}
70 => {
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
if s0a.is_some() { pc = 19; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0i = 0i32;
pc = 34; continue 'run;
}
19 => {
s0a = l0a.clone();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s0a)?.r();
s0a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s1a)?.i();
s0a = rt.array_load(&s0a, s1i)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s0a.clone())])?.i();
pc = 34; continue 'run;
}
34 => {
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s2a)?.i();
s1i = rt.array_load(&s1a, s2i)?.i();
s0i = s0i ^ s1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "key", "[Ljava/lang/Object;", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s2a)?.i();
s1a = rt.array_load(&s1a, s2i)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("=>"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "this$0", "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", &s1a)?.r();
s1a = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap", "value", "[I", &s1a)?.r();
s2a = l0a.clone();
s2i = rt.get_field("it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "index", "I", &s2a)?.i();
s1i = rt.array_load(&s1a, s2i)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "setValue", "(Ljava/lang/Integer;)Ljava/lang/Integer;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Virtual, "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry", "getValue", "()Ljava/lang/Integer;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "it/unimi/dsi/fastutil/objects/Object2IntArrayMap$MapEntry",
    super_name: "java/lang/Object",
    interfaces: &["it/unimi/dsi/fastutil/objects/Object2IntMap$Entry", "java/util/Map$Entry", "it/unimi/dsi/fastutil/objects/ObjectIntPair"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;)V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;I)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getKey", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "left", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()TK;"), annotations: &[] }, default: None },
        MethodInfo { name: "getIntValue", descriptor: "()I", is_static: false, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "rightInt", descriptor: "()I", is_static: false, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(I)I", is_static: false, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "right", descriptor: "(I)Lit/unimi/dsi/fastutil/objects/ObjectIntPair;", is_static: false, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("(I)Lit/unimi/dsi/fastutil/objects/ObjectIntPair<TK;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "getValue", descriptor: "()Ljava/lang/Integer;", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(Ljava/lang/Integer;)Ljava/lang/Integer;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "setValue", descriptor: "(Ljava/lang/Object;)Ljava/lang/Object;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
        MethodInfo { name: "getValue", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1041, signature: None, annotations: &[Annotation { descriptor: "Ljava/lang/Deprecated;", values: &[] }] }, default: None },
    ],
    fields: &[FieldInfo { name: "index", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "this$0", descriptor: "Lit/unimi/dsi/fastutil/objects/Object2IntArrayMap;", is_static: false, constant: None, meta: Meta { access: 0x1010, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: Some("Ljava/lang/Object;Lit/unimi/dsi/fastutil/objects/Object2IntMap$Entry<TK;>;Ljava/util/Map$Entry<TK;Ljava/lang/Integer;>;Lit/unimi/dsi/fastutil/objects/ObjectIntPair<TK;>;"), annotations: &[] },
    record: &[],
};
