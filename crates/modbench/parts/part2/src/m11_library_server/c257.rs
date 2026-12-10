#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut caught_exception: Option<Thrown> = None;
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("net/minecraft/nbt/StreamTagVisitor$ValueResult").and_then(|()| rt.enter(crate::m11_library_server::c323::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", Value::R(s0a.clone()))?;
s0a = match rt.get_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "HALT", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$ValueResult", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 24; continue 'run;
}
23 => {
l0a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = match rt.get_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/nbt/StreamTagVisitor$ValueResult", "BREAK", "Lnet/minecraft/nbt/StreamTagVisitor$ValueResult;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$ValueResult", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 39; continue 'run;
}
38 => {
l0a = s0a.take();
pc = 39; continue 'run;
}
39 => {
s0a = rt.init("net/minecraft/nbt/StreamTagVisitor$EntryResult").and_then(|()| rt.enter(crate::m11_library_server::c322::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", Value::R(s0a.clone()))?;
s0a = match rt.get_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/nbt/StreamTagVisitor$EntryResult", "HALT", "Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$EntryResult", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 63; continue 'run;
}
62 => {
l0a = s0a.take();
pc = 63; continue 'run;
}
63 => {
s0a = match rt.get_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/nbt/StreamTagVisitor$EntryResult", "BREAK", "Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$EntryResult", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 78; continue 'run;
}
77 => {
l0a = s0a.take();
pc = 78; continue 'run;
}
78 => {
s0a = match rt.get_static("net/minecraft/nbt/CompoundTag$2", "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/nbt/StreamTagVisitor$EntryResult", "SKIP", "Lnet/minecraft/nbt/StreamTagVisitor$EntryResult;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/nbt/StreamTagVisitor$EntryResult", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.i();
s2i = 3i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
pc = 93; continue 'run;
}
92 => {
l0a = s0a.take();
pc = 93; continue 'run;
}
93 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 23; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 38; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 62; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 77; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 92; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/nbt/CompoundTag$2",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$EntryResult", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }, FieldInfo { name: "$SwitchMap$net$minecraft$nbt$StreamTagVisitor$ValueResult", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x1020, signature: None, annotations: &[] },
    record: &[],
};
