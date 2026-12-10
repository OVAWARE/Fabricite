#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "getType", "()Lnet/minecraft/nbt/TagType;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/StreamTagVisitor", "visitRootEntry", "(Lnet/minecraft/nbt/TagType;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "CONTINUE", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 28; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "accept", "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
pc = 28; continue 'run;
}
28 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "byteValue", descriptor: "()B" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m12(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "shortValue", descriptor: "()S" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "intValue", descriptor: "()I" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "longValue", descriptor: "()J" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "floatValue", descriptor: "()F" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asNumber", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Outside { call: Call::Virtual, owner: "java/lang/Number", name: "doubleValue", descriptor: "()D" }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "net/minecraft/nbt/Tag", "asByte", "()Ljava/util/Optional;", &[Value::R(s0a.clone())])?.r();
s1a = rt.make_lambda("java/util/function/Function", "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", Target::Mod { code: crate::m11_library_server::c328::m23, descriptor: "(Ljava/lang/Byte;)Ljava/lang/Boolean;", is_static: true }, vec![]);
s0a = rt.invoke(Call::Virtual, "java/util/Optional", "map", "(Ljava/util/function/Function;)Ljava/util/Optional;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m19(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m20(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.invoke(Call::Static, "java/util/Optional", "empty", "()Ljava/util/Optional;", &[])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Virtual, "java/lang/Byte", "byteValue", "()B", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 11; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0i = 1i32;
pc = 12; continue 'run;
}
11 => {
s0i = 0i32;
pc = 12; continue 'run;
}
12 => {
s0a = rt.invoke(Call::Static, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;", &[Value::I(s0i)])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/Tag",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: true,
    methods: &[
        MethodInfo { name: "write", descriptor: "(Ljava/io/DataOutput;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getId", descriptor: "()B", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "getType", descriptor: "()Lnet/minecraft/nbt/TagType;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Lnet/minecraft/nbt/TagType<*>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lnet/minecraft/nbt/Tag;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "sizeInBytes", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/TagVisitor;)V", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "accept", descriptor: "(Lnet/minecraft/nbt/StreamTagVisitor;)Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "acceptAsRoot", descriptor: "(Lnet/minecraft/nbt/StreamTagVisitor;)V", is_static: false, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "asString", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/String;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asNumber", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Number;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asByte", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Byte;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asShort", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Short;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asInt", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Integer;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asLong", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Long;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asFloat", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Float;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asDouble", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Double;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asBoolean", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Ljava/lang/Boolean;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asByteArray", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<[B>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asIntArray", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<[I>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asLongArray", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<[J>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asCompound", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Lnet/minecraft/nbt/CompoundTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "asList", descriptor: "()Ljava/util/Optional;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: Some("()Ljava/util/Optional<Lnet/minecraft/nbt/ListTag;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "lambda$asBoolean$0", descriptor: "(Ljava/lang/Byte;)Ljava/lang/Boolean;", is_static: true, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x100a, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "OBJECT_HEADER", descriptor: "I", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "ARRAY_HEADER", descriptor: "I", is_static: true, constant: Some(Constant::Int(12)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "OBJECT_REFERENCE", descriptor: "I", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "STRING_SIZE", descriptor: "I", is_static: true, constant: Some(Constant::Int(28)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_END", descriptor: "B", is_static: true, constant: Some(Constant::Int(0)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_BYTE", descriptor: "B", is_static: true, constant: Some(Constant::Int(1)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_SHORT", descriptor: "B", is_static: true, constant: Some(Constant::Int(2)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_INT", descriptor: "B", is_static: true, constant: Some(Constant::Int(3)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_LONG", descriptor: "B", is_static: true, constant: Some(Constant::Int(4)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_FLOAT", descriptor: "B", is_static: true, constant: Some(Constant::Int(5)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_DOUBLE", descriptor: "B", is_static: true, constant: Some(Constant::Int(6)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_BYTE_ARRAY", descriptor: "B", is_static: true, constant: Some(Constant::Int(7)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_STRING", descriptor: "B", is_static: true, constant: Some(Constant::Int(8)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_LIST", descriptor: "B", is_static: true, constant: Some(Constant::Int(9)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_COMPOUND", descriptor: "B", is_static: true, constant: Some(Constant::Int(10)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_INT_ARRAY", descriptor: "B", is_static: true, constant: Some(Constant::Int(11)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "TAG_LONG_ARRAY", descriptor: "B", is_static: true, constant: Some(Constant::Int(12)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }, FieldInfo { name: "MAX_DEPTH", descriptor: "I", is_static: true, constant: Some(Constant::Int(512)), meta: Meta { access: 0x19, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x601, signature: None, annotations: &[] },
    record: &[],
};
