#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Collection", "isEmpty", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 13; continue 'run; }
pc = 9; continue 'run;
}
9 => {
s0a = rt.get_static("org/spongepowered/configurate/NodePathImpl", "EMPTY", "Lorg/spongepowered/configurate/NodePath;")?.r();
return Ok(Value::R(s0a.clone()));
}
13 => {
s0a = rt.new_object("org/spongepowered/configurate/NodePathImpl")?;
s1a = s0a.clone(); 
s2a = l0a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Collection", "toArray", "()[Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s3i = 0i32;
rt.enter(crate::m1_org_spongepowered_configurate_core::c26::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("org/spongepowered/configurate/NodePathImpl", "EMPTY", "Lorg/spongepowered/configurate/NodePath;")?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/spongepowered/configurate/NodePath",
    super_name: "java/lang/Object",
    interfaces: &["java/lang/Iterable"],
    is_interface: true,
    methods: &[
        MethodInfo { name: "of", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/NodePath;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "of", descriptor: "(Ljava/util/Collection;)Lorg/spongepowered/configurate/NodePath;", is_static: true, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: Some("(Ljava/util/Collection<*>;)Lorg/spongepowered/configurate/NodePath;"), annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "([Ljava/lang/Object;)Lorg/spongepowered/configurate/NodePath;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x89, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "path", descriptor: "()Lorg/spongepowered/configurate/NodePath;", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "get", descriptor: "(I)Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "size", descriptor: "()I", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "array", descriptor: "()[Ljava/lang/Object;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "withAppendedChild", descriptor: "(Ljava/lang/Object;)Lorg/spongepowered/configurate/NodePath;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "with", descriptor: "(ILjava/lang/Object;)Lorg/spongepowered/configurate/NodePath;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "plus", descriptor: "(Lorg/spongepowered/configurate/NodePath;)Lorg/spongepowered/configurate/NodePath;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "iterator", descriptor: "()Ljava/util/Iterator;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: Some("()Ljava/util/Iterator<Ljava/lang/Object;>;"), annotations: &[] }, default: None },
        MethodInfo { name: "copy", descriptor: "()Lorg/spongepowered/configurate/NodePath;", is_static: false, code: None, subscribes: None, meta: Meta { access: 0x401, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[],
    annotations: &[],
    meta: Meta { access: 0x601, signature: Some("Ljava/lang/Object;Ljava/lang/Iterable<Ljava/lang/Object;>;"), annotations: &[] },
    record: &[],
};
