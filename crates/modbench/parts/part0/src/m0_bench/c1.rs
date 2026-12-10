#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s4d: f64 = 0f64;
let mut s5a: Ref = None;
let mut s6a: Ref = None;
let mut s6d: f64 = 0f64;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.invoke(Call::Special, "java/lang/Object", "<init>", "()V", &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = Some(rt.intern("Alex"));
rt.put_field("bench/Bench$PlayerData", "name", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 7i32;
rt.put_field("bench/Bench$PlayerData", "level", &s0a, Value::I(s1i))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/ArrayList")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("base"));
s4a = Some(rt.intern("farm"));
s5a = Some(rt.intern("nether"));
s3a = rt.invoke(Call::Static, "java/util/List", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/List;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(Ljava/util/Collection;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("bench/Bench$PlayerData", "homes", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1a = rt.new_object("java/util/LinkedHashMap")?;
s2a = s1a.clone(); 
s3a = Some(rt.intern("kills"));
s4d = f64::from_bits(0x4028000000000000);
s4a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s4d)])?.r();
s5a = Some(rt.intern("deaths"));
s6d = f64::from_bits(0x4008000000000000);
s6a = rt.invoke(Call::Static, "java/lang/Double", "valueOf", "(D)Ljava/lang/Double;", &[Value::D(s6d)])?.r();
s3a = rt.invoke(Call::Static, "java/util/Map", "of", "(Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;Ljava/lang/Object;)Ljava/util/Map;", &[Value::R(s3a.clone()), Value::R(s4a.clone()), Value::R(s5a.clone()), Value::R(s6a.clone())])?.r();
rt.invoke(Call::Special, "java/util/LinkedHashMap", "<init>", "(Ljava/util/Map;)V", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?;
rt.put_field("bench/Bench$PlayerData", "stats", &s0a, Value::R(s1a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "bench/Bench$PlayerData",
    super_name: "java/lang/Object",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "name", descriptor: "Ljava/lang/String;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "level", descriptor: "I", is_static: false, constant: None, meta: Meta { access: 0x0, signature: None, annotations: &[] } }, FieldInfo { name: "homes", descriptor: "Ljava/util/List;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/List<Ljava/lang/String;>;"), annotations: &[] } }, FieldInfo { name: "stats", descriptor: "Ljava/util/Map;", is_static: false, constant: None, meta: Meta { access: 0x0, signature: Some("Ljava/util/Map<Ljava/lang/String;Ljava/lang/Double;>;"), annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
