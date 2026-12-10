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
s0a = rt.init("net/minecraft/core/Direction$Axis").and_then(|()| rt.enter(crate::m11_library_server::c30::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$core$Direction$Axis", Value::R(s0a.clone()))?;
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$core$Direction$Axis", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/core/Direction$Axis", "X", "Lnet/minecraft/core/Direction$Axis;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741824; continue 'run; } };
pc = 24; continue 'run;
}
23 => {
l0a = s0a.take();
pc = 24; continue 'run;
}
24 => {
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$core$Direction$Axis", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/core/Direction$Axis", "Y", "Lnet/minecraft/core/Direction$Axis;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741825; continue 'run; } };
pc = 39; continue 'run;
}
38 => {
l0a = s0a.take();
pc = 39; continue 'run;
}
39 => {
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$core$Direction$Axis", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/core/Direction$Axis", "Z", "Lnet/minecraft/core/Direction$Axis;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/core/Direction$Axis", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } }.i();
s2i = 3i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741826; continue 'run; } };
pc = 54; continue 'run;
}
53 => {
l0a = s0a.take();
pc = 54; continue 'run;
}
54 => {
s0a = rt.init("net/minecraft/world/level/block/Rotation").and_then(|()| rt.enter(crate::m11_library_server::c2287::m0, &[]))?.r();
s0i = rt.array_length(&s0a)?;
s0a = rt.new_array(b'I', s0i)?;
rt.put_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", Value::R(s0a.clone()))?;
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } }.i();
s2i = 1i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741827; continue 'run; } };
pc = 78; continue 'run;
}
77 => {
l0a = s0a.take();
pc = 78; continue 'run;
}
78 => {
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/world/level/block/Rotation", "CLOCKWISE_180", "Lnet/minecraft/world/level/block/Rotation;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } }.i();
s2i = 2i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741828; continue 'run; } };
pc = 93; continue 'run;
}
92 => {
l0a = s0a.take();
pc = 93; continue 'run;
}
93 => {
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/world/level/block/Rotation", "COUNTERCLOCKWISE_90", "Lnet/minecraft/world/level/block/Rotation;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } }.i();
s2i = 3i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741829; continue 'run; } };
pc = 108; continue 'run;
}
107 => {
l0a = s0a.take();
pc = 108; continue 'run;
}
108 => {
s0a = match rt.get_static("net/minecraft/core/BlockPos$8", "$SwitchMap$net$minecraft$world$level$block$Rotation", "[I") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.r();
s1a = match rt.get_static("net/minecraft/world/level/block/Rotation", "NONE", "Lnet/minecraft/world/level/block/Rotation;") { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.r();
s1i = match rt.invoke(Call::Virtual, "net/minecraft/world/level/block/Rotation", "ordinal", "()I", &[Value::R(s1a.clone())]) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } }.i();
s2i = 4i32;
match rt.array_store(&s0a, s1i, Value::I(s2i)) { Ok(value) => value, Err(thrown) => { caught_exception = Some(thrown); pc = 1073741830; continue 'run; } };
pc = 123; continue 'run;
}
122 => {
l0a = s0a.take();
pc = 123; continue 'run;
}
123 => {
return Ok(Value::Void);
}
1073741824 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 23; continue 'run; } return Err(thrown); }
1073741825 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 38; continue 'run; } return Err(thrown); }
1073741826 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 53; continue 'run; } return Err(thrown); }
1073741827 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 77; continue 'run; } return Err(thrown); }
1073741828 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 92; continue 'run; } return Err(thrown); }
1073741829 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 107; continue 'run; } return Err(thrown); }
1073741830 => { let Some(thrown) = caught_exception.take() else { return Err(rt.unsupported("a lost exception")); }; if rt.instance_of(&Some(thrown.0.clone()), "java/lang/NoSuchFieldError") { s0a = Some(thrown.0); pc = 122; continue 'run; } return Err(thrown); }
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "net/minecraft/core/BlockPos$8",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "$SwitchMap$net$minecraft$world$level$block$Rotation", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }, FieldInfo { name: "$SwitchMap$net$minecraft$core$Direction$Axis", descriptor: "[I", is_static: true, constant: None, meta: Meta { access: 0x1018, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x1020, signature: None, annotations: &[] },
    record: &[],
};
