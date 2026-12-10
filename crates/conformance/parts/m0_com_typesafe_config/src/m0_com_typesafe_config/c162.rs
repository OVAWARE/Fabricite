#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/TokenType", "$VALUES", "[Lcom/typesafe/config/impl/TokenType;")?.r();
s0a = rt.invoke(Call::Virtual, "[Lcom/typesafe/config/impl/TokenType;", "clone", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "[Lcom/typesafe/config/impl/TokenType;")?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = l1a.clone();
s2i = l2i;
rt.invoke(Call::Special, "java/lang/Enum", "<init>", "(Ljava/lang/String;I)V", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::I(s2i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("START"));
s3i = 0i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "START", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("END"));
s3i = 1i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "END", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("COMMA"));
s3i = 2i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "COMMA", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("EQUALS"));
s3i = 3i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "EQUALS", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("COLON"));
s3i = 4i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "COLON", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("OPEN_CURLY"));
s3i = 5i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "OPEN_CURLY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CLOSE_CURLY"));
s3i = 6i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "CLOSE_CURLY", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("OPEN_SQUARE"));
s3i = 7i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "OPEN_SQUARE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CLOSE_SQUARE"));
s3i = 8i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "CLOSE_SQUARE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("VALUE"));
s3i = 9i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "VALUE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("NEWLINE"));
s3i = 10i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "NEWLINE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("UNQUOTED_TEXT"));
s3i = 11i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "UNQUOTED_TEXT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("IGNORED_WHITESPACE"));
s3i = 12i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "IGNORED_WHITESPACE", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("SUBSTITUTION"));
s3i = 13i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "SUBSTITUTION", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("PROBLEM"));
s3i = 14i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "PROBLEM", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("COMMENT"));
s3i = 15i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "COMMENT", Value::R(s0a.clone()))?;
s0a = rt.new_object("com/typesafe/config/impl/TokenType")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("PLUS_EQUALS"));
s3i = 16i32;
rt.enter(crate::m0_com_typesafe_config::c162::m2, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
rt.put_static("com/typesafe/config/impl/TokenType", "PLUS_EQUALS", Value::R(s0a.clone()))?;
s0i = 17i32;
s0a = rt.new_ref_array("com/typesafe/config/impl/TokenType", s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "START", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "END", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "COMMA", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "EQUALS", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 4i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "COLON", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 5i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "OPEN_CURLY", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 6i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "CLOSE_CURLY", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 7i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "OPEN_SQUARE", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 8i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "CLOSE_SQUARE", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 9i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "VALUE", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 10i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "NEWLINE", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 11i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "UNQUOTED_TEXT", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 12i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "IGNORED_WHITESPACE", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 13i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "SUBSTITUTION", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 14i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "PROBLEM", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 15i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "COMMENT", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
s1a = s0a.clone(); 
s2i = 16i32;
s3a = rt.get_static("com/typesafe/config/impl/TokenType", "PLUS_EQUALS", "Lcom/typesafe/config/impl/TokenType;")?.r();
rt.array_store(&s1a, s2i, Value::R(s3a.clone()))?;
rt.put_static("com/typesafe/config/impl/TokenType", "$VALUES", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/TokenType",
    super_name: "java/lang/Enum",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "values", descriptor: "()[Lcom/typesafe/config/impl/TokenType;", is_static: true, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueOf", descriptor: "(Ljava/lang/String;)Lcom/typesafe/config/impl/TokenType;", is_static: true, code: None, subscribes: None, meta: Meta { access: 0x9, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Ljava/lang/String;I)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: Some("()V"), annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "START", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "END", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "COMMA", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "EQUALS", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "COLON", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "OPEN_CURLY", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CLOSE_CURLY", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "OPEN_SQUARE", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "CLOSE_SQUARE", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "VALUE", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "NEWLINE", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "UNQUOTED_TEXT", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "IGNORED_WHITESPACE", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "SUBSTITUTION", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "PROBLEM", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "COMMENT", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "PLUS_EQUALS", descriptor: "Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x4019, signature: None, annotations: &[] } }, FieldInfo { name: "$VALUES", descriptor: "[Lcom/typesafe/config/impl/TokenType;", is_static: true, constant: None, meta: Meta { access: 0x101a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x4030, signature: Some("Ljava/lang/Enum<Lcom/typesafe/config/impl/TokenType;>;"), annotations: &[] },
    record: &[],
};
