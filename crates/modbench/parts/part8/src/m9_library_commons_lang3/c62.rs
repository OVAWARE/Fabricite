#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c333::m1, &[Value::R(s0a.clone())])?;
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
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
let mut s5a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
    l2i = args.get(2).map_or(0i32, |value| value.i());
    l3a = args.get(3).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = l2i;
if s0i == 0 { pc = 14; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = rt.new_object("java/lang/IllegalStateException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("CsvEscaper should never reach the [1] index"));
rt.invoke(Call::Special, "java/lang/IllegalStateException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
14 => {
s0a = l1a.clone();
s0a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_SEARCH_CHARS", "[C")?.r();
s0i = rt.init("org/apache/commons/lang3/StringUtils").and_then(|()| rt.enter(crate::m9_library_commons_lang3::c65::m25, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.i();
if s0i == 0 { pc = 42; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l3a.clone();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 95; continue 'run;
}
42 => {
s0a = l3a.clone();
s1i = 34i32;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s1a = rt.get_static("org/apache/commons/lang3/Strings", "CS", "Lorg/apache/commons/lang3/Strings;")?.r();
s2a = l1a.clone();
s2a = rt.invoke(Call::Interface, "java/lang/CharSequence", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
s3a = rt.get_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_QUOTE_STR", "Ljava/lang/String;")?.r();
s4a = rt.new_object("java/lang/StringBuilder")?;
s5a = s4a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s5a.clone())])?;
s5a = rt.get_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_QUOTE_STR", "Ljava/lang/String;")?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s5a = rt.get_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_QUOTE_STR", "Ljava/lang/String;")?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s4a.clone()), Value::R(s5a.clone())])?.r();
s4a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s4a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "org/apache/commons/lang3/Strings", "replace", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone()), Value::R(s4a.clone())])?.r();
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l3a.clone();
s1i = 34i32;
rt.invoke(Call::Virtual, "java/io/Writer", "write", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 95; continue 'run;
}
95 => {
s0a = l1a.clone();
s1i = 0i32;
s2a = l1a.clone();
s2i = rt.invoke(Call::Interface, "java/lang/CharSequence", "length", "()I", &[Value::R(s2a.clone())])?.i();
s0i = rt.invoke(Call::Static, "java/lang/Character", "codePointCount", "(Ljava/lang/CharSequence;II)I", &[Value::R(s0a.clone()), Value::I(s1i), Value::I(s2i)])?.i();
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m9_library_commons_lang3::c62::m0, &[Value::R(s0a.clone())])?;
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
let mut s2i: i32 = 0i32;
let mut s3i: i32 = 0i32;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 34i32;
s0a = rt.invoke(Call::Static, "java/lang/String", "valueOf", "(C)Ljava/lang/String;", &[Value::I(s0i)])?.r();
rt.put_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_QUOTE_STR", Value::R(s0a.clone()))?;
s0i = 4i32;
s0a = rt.new_array(b'C', s0i)?;
s1a = s0a.clone(); 
s2i = 0i32;
s3i = 44i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 1i32;
s3i = 34i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 2i32;
s3i = 13i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
s1a = s0a.clone(); 
s2i = 3i32;
s3i = 10i32;
rt.array_store(&s1a, s2i, Value::I(s3i))?;
rt.put_static("org/apache/commons/lang3/StringEscapeUtils$CsvEscaper", "CSV_SEARCH_CHARS", Value::R(s0a.clone()))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "org/apache/commons/lang3/StringEscapeUtils$CsvEscaper",
    super_name: "org/apache/commons/lang3/text/translate/CharSequenceTranslator",
    interfaces: &[],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "translate", descriptor: "(Ljava/lang/CharSequence;ILjava/io/Writer;)I", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lorg/apache/commons/lang3/StringEscapeUtils$1;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x1000, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<clinit>", descriptor: "()V", is_static: true, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "CSV_DELIMITER", descriptor: "C", is_static: true, constant: Some(Constant::Int(44)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CSV_QUOTE", descriptor: "C", is_static: true, constant: Some(Constant::Int(34)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CSV_QUOTE_STR", descriptor: "Ljava/lang/String;", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "CSV_SEARCH_CHARS", descriptor: "[C", is_static: true, constant: None, meta: Meta { access: 0x1a, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x30, signature: None, annotations: &[] },
    record: &[],
};
