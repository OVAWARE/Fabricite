#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_mut, clippy::all)]
use calcite_modkit::class::*;
use calcite_modkit::rt::{Call, Rt, Thrown};
use calcite_modkit::value::*;

pub fn m0(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = None;
rt.enter(crate::m0_com_typesafe_config::c50::m0, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m1(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
rt.enter(crate::m0_com_typesafe_config::c139::m0, &[Value::R(s0a.clone())])?;
s0a = l0a.clone();
s1a = l1a.clone();
rt.put_field("com/typesafe/config/impl/SerializedConfigValue", "value", &s0a, Value::R(s1a.clone()))?;
s0a = l0a.clone();
s1i = 0i32;
rt.put_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m2(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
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
s1a = rt.invoke(Call::Interface, "com/typesafe/config/Config", "root", "()Lcom/typesafe/config/ConfigObject;", &[Value::R(s1a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c139::m1, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1i = 1i32;
rt.put_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", &s0a, Value::I(s1i))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m3(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s0a)?.i();
if s0i == 0 { pc = 20; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigObject")?;
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "toConfig", "()Lcom/typesafe/config/Config;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
20 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s0a)?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m4(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I")?.r();
s1a = l1a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 64, 2i32 => 77, 3i32 => 93, 4i32 => 109, 5i32 => 125, 6i32 => 138, 7i32 => 151, 8i32 => 216, 9i32 => 216, 10i32 => 216, _ => 219 }; continue 'run;
}
64 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 246; continue 'run;
}
77 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 246; continue 'run;
}
93 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 246; continue 'run;
}
109 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/Integer")?;
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 246; continue 'run;
}
125 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 246; continue 'run;
}
138 => {
s0a = l0a.clone();
s1a = l2a.clone();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 246; continue 'run;
}
151 => {
s0a = l2a.clone();
s0a = rt.check_cast(s0a.take(), "java/util/List")?;
l3a = s0a.take();
s0a = l3a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "size", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0a = l0a.clone();
s1i = l4i;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/List", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 180; continue 'run;
}
180 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 213; continue 'run; }
pc = 190; continue 'run;
}
190 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/lang/String")?;
l6a = s0a.take();
s0a = l0a.clone();
s1a = l6a.clone();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 180; continue 'run;
}
213 => {
pc = 246; continue 'run;
}
216 => {
pc = 246; continue 'run;
}
219 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unhandled field from origin: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l1a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
246 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m5(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut l7a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
if s0a.is_none() { pc = 13; continue 'run; }
pc = 4; continue 'run;
}
4 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SimpleConfigOrigin", "toFieldsDelta", "(Lcom/typesafe/config/impl/SimpleConfigOrigin;)Ljava/util/Map;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
pc = 17; continue 'run;
}
13 => {
s0a = rt.invoke(Call::Static, "java/util/Collections", "emptyMap", "()Ljava/util/Map;", &[])?.r();
l3a = s0a.take();
pc = 17; continue 'run;
}
17 => {
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 30; continue 'run;
}
30 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 104; continue 'run; }
pc = 40; continue 'run;
}
40 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l5a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$FieldOut")?;
s1a = s0a.clone(); 
s2a = l5a.clone();
s2a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/SerializedConfigValue$SerializedField")?;
rt.enter(crate::m0_com_typesafe_config::c136::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l6a = s0a.take();
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
l7a = s0a.take();
s0a = l6a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "data", "Ljava/io/DataOutput;", &s0a)?.r();
s1a = l6a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "code", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", &s1a)?.r();
s2a = l7a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m4, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l0a.clone();
s1a = l6a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
pc = 30; continue 'run;
}
104 => {
s0a = l0a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m12, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m6(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5i: i32 = 0i32;
let mut l6a: Ref = None;
let mut l7i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/util/EnumMap")?;
s1a = s0a.clone(); 
s2a = Some(Obj::class("com/typesafe/config/impl/SerializedConfigValue$SerializedField"));
rt.invoke(Call::Special, "java/util/EnumMap", "<init>", "(Ljava/lang/Class;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
pc = 10; continue 'run;
}
10 => {
s0a = None;
l3a = s0a.take();
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m13, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedField", "[I")?.r();
s1a = l4a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 110, 2i32 => 127, 3i32 => 147, 4i32 => 167, 5i32 => 187, 6i32 => 204, 7i32 => 221, 8i32 => 283, 9i32 => 283, 10i32 => 283, 11i32 => 104, 12i32 => 296, 13i32 => 296, 14i32 => 296, 15i32 => 296, 16i32 => 324, _ => 328 }; continue 'run;
}
104 => {
s0a = l1a.clone();
s1a = l2a.clone();
s0a = rt.init("com/typesafe/config/impl/SimpleConfigOrigin").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c154::m31, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
return Ok(Value::R(s0a.clone()));
}
110 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
127 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
147 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
167 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readUnsignedByte", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.invoke(Call::Static, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;", &[Value::I(s0i)])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
187 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
204 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l3a = s0a.take();
pc = 328; continue 'run;
}
221 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l5i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2i = l5i;
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l6a = s0a.take();
s0i = 0i32;
l7i = s0i;
pc = 250; continue 'run;
}
250 => {
s0i = l7i;
s1i = l5i;
if s0i >= s1i { pc = 277; continue 'run; }
pc = 257; continue 'run;
}
257 => {
s0a = l6a.clone();
s1a = l0a.clone();
s1a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l7i = l7i.wrapping_add(1i32);
pc = 250; continue 'run;
}
277 => {
s0a = l6a.clone();
l3a = s0a.take();
pc = 328; continue 'run;
}
283 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = Some(rt.intern(""));
l3a = s0a.take();
pc = 328; continue 'run;
}
296 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Not expecting this field here: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l4a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
324 => {
s0a = l0a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m14, &[Value::R(s0a.clone())]))?;
pc = 328; continue 'run;
}
328 => {
s0a = l3a.clone();
if s0a.is_none() { pc = 342; continue 'run; }
pc = 332; continue 'run;
}
332 => {
s0a = l2a.clone();
s1a = l4a.clone();
s2a = l3a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
pc = 342; continue 'run;
}
342 => {
pc = 10; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m7(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut l5a: Ref = None;
let mut l6a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1d: f64 = 0f64;
let mut s1i: i32 = 0i32;
let mut s1j: i64 = 0i64;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m4, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I")?.r();
s1a = l2a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 68, 2i32 => 87, 3i32 => 90, 4i32 => 122, 5i32 => 154, 6i32 => 186, 7i32 => 202, 8i32 => 270, _ => 368 }; continue 'run;
}
68 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigBoolean")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigBoolean", "unwrapped", "()Ljava/lang/Boolean;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Boolean", "booleanValue", "()Z", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeBoolean", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
pc = 368; continue 'run;
}
87 => {
pc = 368; continue 'run;
}
90 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigInt")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigInt", "unwrapped", "()Ljava/lang/Integer;", &[Value::R(s1a.clone())])?.r();
s1i = rt.invoke(Call::Virtual, "java/lang/Integer", "intValue", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNumber")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "transformToString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 368; continue 'run;
}
122 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigLong")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigLong", "unwrapped", "()Ljava/lang/Long;", &[Value::R(s1a.clone())])?.r();
s1j = rt.invoke(Call::Virtual, "java/lang/Long", "longValue", "()J", &[Value::R(s1a.clone())])?.j();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeLong", "(J)V", &[Value::R(s0a.clone()), Value::J(s1j)])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNumber")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "transformToString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 368; continue 'run;
}
154 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigDouble")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigDouble", "unwrapped", "()Ljava/lang/Double;", &[Value::R(s1a.clone())])?.r();
s1d = rt.invoke(Call::Virtual, "java/lang/Double", "doubleValue", "()D", &[Value::R(s1a.clone())])?.d();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeDouble", "(D)V", &[Value::R(s0a.clone()), Value::D(s1d)])?;
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigNumber")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigNumber", "transformToString", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 368; continue 'run;
}
186 => {
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/ConfigString")?;
s1a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/ConfigString", "unwrapped", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 368; continue 'run;
}
202 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigList")?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l3a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l4a = s0a.take();
pc = 227; continue 'run;
}
227 => {
s0a = l4a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 267; continue 'run; }
pc = 237; continue 'run;
}
237 => {
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigValue")?;
l5a = s0a.take();
s0a = l0a.clone();
s1a = l5a.clone();
s2a = l3a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigList", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
pc = 227; continue 'run;
}
267 => {
pc = 368; continue 'run;
}
270 => {
s0a = l1a.clone();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/ConfigObject")?;
l4a = s0a.take();
s0a = l0a.clone();
s1a = l4a.clone();
s1i = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "size", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l4a.clone();
s0a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "entrySet", "()Ljava/util/Set;", &[Value::R(s0a.clone())])?.r();
s0a = rt.invoke(Call::Interface, "java/util/Set", "iterator", "()Ljava/util/Iterator;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
pc = 303; continue 'run;
}
303 => {
s0a = l5a.clone();
s0i = rt.invoke(Call::Interface, "java/util/Iterator", "hasNext", "()Z", &[Value::R(s0a.clone())])?.i();
if s0i == 0 { pc = 368; continue 'run; }
pc = 313; continue 'run;
}
313 => {
s0a = l5a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Iterator", "next", "()Ljava/lang/Object;", &[Value::R(s0a.clone())])?.r();
s0a = rt.check_cast(s0a.take(), "java/util/Map$Entry")?;
l6a = s0a.take();
s0a = l0a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "java/lang/String")?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeUTF", "(Ljava/lang/String;)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = l0a.clone();
s1a = l6a.clone();
s1a = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/ConfigValue")?;
s2a = l4a.clone();
s2a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigObject", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s2a.clone())])?.r();
s2a = rt.check_cast(s2a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
pc = 303; continue 'run;
}
368 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m8(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l11a: Ref = None;
let mut l12i: i32 = 0i32;
let mut l13a: Ref = None;
let mut l14i: i32 = 0i32;
let mut l15a: Ref = None;
let mut l16i: i32 = 0i32;
let mut l17a: Ref = None;
let mut l18a: Ref = None;
let mut l1a: Ref = None;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut l4i: i32 = 0i32;
let mut l5a: Ref = None;
let mut l6j: i64 = 0i64;
let mut l8a: Ref = None;
let mut l9d: f64 = 0f64;
let mut s0a: Ref = None;
let mut s0d: f64 = 0f64;
let mut s0i: i32 = 0i32;
let mut s0j: i64 = 0i64;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
let mut s3a: Ref = None;
let mut s3d: f64 = 0f64;
let mut s3i: i32 = 0i32;
let mut s3j: i64 = 0i64;
let mut s4a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readUnsignedByte", "()I", &[Value::R(s0a.clone())])?.i();
l2i = s0i;
s0i = l2i;
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedValueType").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c138::m3, &[Value::I(s0i)]))?.r();
l3a = s0a.take();
s0a = l3a.clone();
if s0a.is_some() { pc = 43; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unknown serialized value type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l2i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
43 => {
s0a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$1", "$SwitchMap$com$typesafe$config$impl$SerializedConfigValue$SerializedValueType", "[I")?.r();
s1a = l3a.clone();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedValueType", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
s0i = rt.array_load(&s0a, s1i)?.i();
pc = match s0i { 1i32 => 96, 2i32 => 111, 3i32 => 120, 4i32 => 149, 5i32 => 178, 6i32 => 207, 7i32 => 222, 8i32 => 285, _ => 358 }; continue 'run;
}
96 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigBoolean")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3i = rt.invoke(Call::Interface, "java/io/DataInput", "readBoolean", "()Z", &[Value::R(s3a.clone())])?.i();
rt.enter(crate::m0_com_typesafe_config::c54::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i)])?;
return Ok(Value::R(s0a.clone()));
}
111 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigNull")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
rt.enter(crate::m0_com_typesafe_config::c89::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
120 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l4i = s0i;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l5a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigInt")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3i = l4i;
s4a = l5a.clone();
rt.enter(crate::m0_com_typesafe_config::c76::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::I(s3i), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
149 => {
s0a = l0a.clone();
s0j = rt.invoke(Call::Interface, "java/io/DataInput", "readLong", "()J", &[Value::R(s0a.clone())])?.j();
l6j = s0j;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l8a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigLong")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3j = l6j;
s4a = l8a.clone();
rt.enter(crate::m0_com_typesafe_config::c77::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::J(s3j), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
178 => {
s0a = l0a.clone();
s0d = rt.invoke(Call::Interface, "java/io/DataInput", "readDouble", "()D", &[Value::R(s0a.clone())])?.d();
l9d = s0d;
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l11a = s0a.take();
s0a = rt.new_object("com/typesafe/config/impl/ConfigDouble")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3d = l9d;
s4a = l11a.clone();
rt.enter(crate::m0_com_typesafe_config::c60::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::D(s3d), Value::R(s4a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
207 => {
s0a = rt.new_object("com/typesafe/config/impl/ConfigString$Quoted")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l0a.clone();
s3a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c95::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
222 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l12i = s0i;
s0a = rt.new_object("java/util/ArrayList")?;
s1a = s0a.clone(); 
s2i = l12i;
rt.invoke(Call::Special, "java/util/ArrayList", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l13a = s0a.take();
s0i = 0i32;
l14i = s0i;
pc = 244; continue 'run;
}
244 => {
s0i = l14i;
s1i = l12i;
if s0i >= s1i { pc = 274; continue 'run; }
pc = 251; continue 'run;
}
251 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l15a = s0a.take();
s0a = l13a.clone();
s1a = l15a.clone();
s0i = rt.invoke(Call::Interface, "java/util/List", "add", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
l14i = l14i.wrapping_add(1i32);
pc = 244; continue 'run;
}
274 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigList")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l13a.clone();
rt.enter(crate::m0_com_typesafe_config::c148::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
285 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l14i = s0i;
s0a = rt.new_object("java/util/HashMap")?;
s1a = s0a.clone(); 
s2i = l14i;
rt.invoke(Call::Special, "java/util/HashMap", "<init>", "(I)V", &[Value::R(s1a.clone()), Value::I(s2i)])?;
l15a = s0a.take();
s0i = 0i32;
l16i = s0i;
pc = 307; continue 'run;
}
307 => {
s0i = l16i;
s1i = l14i;
if s0i >= s1i { pc = 347; continue 'run; }
pc = 314; continue 'run;
}
314 => {
s0a = l0a.clone();
s0a = rt.invoke(Call::Interface, "java/io/DataInput", "readUTF", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
l17a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m10, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l18a = s0a.take();
s0a = l15a.clone();
s1a = l17a.clone();
s2a = l18a.clone();
s0a = rt.invoke(Call::Interface, "java/util/Map", "put", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())])?.r();
l16i = l16i.wrapping_add(1i32);
pc = 307; continue 'run;
}
347 => {
s0a = rt.new_object("com/typesafe/config/impl/SimpleConfigObject")?;
s1a = s0a.clone(); 
s2a = l1a.clone();
s3a = l15a.clone();
rt.enter(crate::m0_com_typesafe_config::c152::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone()), Value::R(s3a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
358 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("Unhandled serialized value type: "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = l3a.clone();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m9(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
    l2a = args.get(2).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$FieldOut")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_ORIGIN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.enter(crate::m0_com_typesafe_config::c136::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l3a = s0a.take();
s0a = l3a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "data", "Ljava/io/DataOutput;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.invoke(Call::Interface, "com/typesafe/config/ConfigValue", "origin", "()Lcom/typesafe/config/ConfigOrigin;", &[Value::R(s1a.clone())])?.r();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SimpleConfigOrigin")?;
s2a = l2a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m5, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l0a.clone();
s1a = l3a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$FieldOut")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_DATA", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.enter(crate::m0_com_typesafe_config::c136::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l4a = s0a.take();
s0a = l4a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "data", "Ljava/io/DataOutput;", &s0a)?.r();
s1a = l1a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m7, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
s1a = l4a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l0a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m12, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m10(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut l4a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = None;
l2a = s0a.take();
s0a = None;
l3a = s0a.take();
pc = 4; continue 'run;
}
4 => {
s0a = l0a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m13, &[Value::R(s0a.clone())]))?.r();
l4a = s0a.take();
s0a = l4a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 34; continue 'run; }
pc = 18; continue 'run;
}
18 => {
s0a = l2a.clone();
if s0a.is_some() { pc = 32; continue 'run; }
pc = 22; continue 'run;
}
22 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("No value data found in serialization of value"));
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
32 => {
s0a = l2a.clone();
return Ok(Value::R(s0a.clone()));
}
34 => {
s0a = l4a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_DATA", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 72; continue 'run; }
pc = 42; continue 'run;
}
42 => {
s0a = l3a.clone();
if s0a.is_some() { pc = 56; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("Origin must be stored before value data"));
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
56 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s1a = l3a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m8, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l2a = s0a.take();
pc = 100; continue 'run;
}
72 => {
s0a = l4a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "VALUE_ORIGIN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 96; continue 'run; }
pc = 80; continue 'run;
}
80 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m6, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?.r();
l3a = s0a.take();
pc = 100; continue 'run;
}
96 => {
s0a = l0a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m14, &[Value::R(s0a.clone())]))?;
pc = 100; continue 'run;
}
100 => {
pc = 4; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m11(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "bytes", "Ljava/io/ByteArrayOutputStream;", &s0a)?.r();
s0a = rt.invoke(Call::Virtual, "java/io/ByteArrayOutputStream", "toByteArray", "()[B", &[Value::R(s0a.clone())])?.r();
l2a = s0a.take();
s0a = l0a.clone();
s1a = l1a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "code", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", &s1a)?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = l2a.clone();
s1i = rt.array_length(&s1a)?;
rt.invoke(Call::Interface, "java/io/DataOutput", "writeInt", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l0a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "java/io/DataOutput", "write", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
return Ok(Value::Void);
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
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeByte", "(I)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m13(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s3i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readUnsignedByte", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0i = l1i;
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "UNKNOWN", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
s1i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ordinal", "()I", &[Value::R(s1a.clone())])?.i();
if s0i != s1i { pc = 49; continue 'run; }
pc = 17; continue 'run;
}
17 => {
s0a = rt.new_object("java/io/IOException")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(rt.intern("field code "));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3i = l1i;
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(I)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::I(s3i)])?.r();
s3a = Some(rt.intern(" is not supposed to be on the wire"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.invoke(Call::Special, "java/io/IOException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
49 => {
s0i = l1i;
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue$SerializedField").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c137::m3, &[Value::I(s0i)]))?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m14(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut l2i: i32 = 0i32;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.get(0).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l0a.clone();
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
l1i = s0i;
s0a = l0a.clone();
s1i = l1i;
s0i = rt.invoke(Call::Interface, "java/io/DataInput", "skipBytes", "(I)I", &[Value::R(s0a.clone()), Value::I(s1i)])?.i();
l2i = s0i;
s0i = l2i;
s1i = l1i;
if s0i >= s1i { pc = 33; continue 'run; }
pc = 20; continue 'run;
}
20 => {
s0i = l1i;
s1i = l2i;
s0i = s0i.wrapping_sub(s1i);
s0a = rt.new_array(b'B', s0i)?;
l3a = s0a.take();
s0a = l0a.clone();
s1a = l3a.clone();
rt.invoke(Call::Interface, "java/io/DataInput", "readFully", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
pc = 33; continue 'run;
}
33 => {
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m15(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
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
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s0a)?.r();
s0a = rt.check_cast(s0a.take(), "com/typesafe/config/impl/AbstractConfigValue")?;
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/AbstractConfigValue", "resolveStatus", "()Lcom/typesafe/config/impl/ResolveStatus;", &[Value::R(s0a.clone())])?.r();
s1a = rt.get_static("com/typesafe/config/impl/ResolveStatus", "RESOLVED", "Lcom/typesafe/config/impl/ResolveStatus;")?.r();
if Rt::strings_equal(&s0a, &s1a) { pc = 26; continue 'run; }
pc = 16; continue 'run;
}
16 => {
s0a = rt.new_object("java/io/NotSerializableException")?;
s1a = s0a.clone(); 
s2a = Some(rt.intern("tried to serialize a value with unresolved substitutions, need to Config#resolve() first, see API docs"));
rt.invoke(Call::Special, "java/io/NotSerializableException", "<init>", "(Ljava/lang/String;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
26 => {
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$FieldOut")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_VALUE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.enter(crate::m0_com_typesafe_config::c136::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "data", "Ljava/io/DataOutput;", &s0a)?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s1a)?.r();
s2a = None;
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m9, &[Value::R(s0a.clone()), Value::R(s1a.clone()), Value::R(s2a.clone())]))?;
s0a = l1a.clone();
s1a = l2a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = rt.new_object("com/typesafe/config/impl/SerializedConfigValue$FieldOut")?;
s1a = s0a.clone(); 
s2a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_WAS_CONFIG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
rt.enter(crate::m0_com_typesafe_config::c136::m0, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
l2a = s0a.take();
s0a = l2a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue$FieldOut", "data", "Ljava/io/DataOutput;", &s0a)?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s1a)?.i();
rt.invoke(Call::Interface, "java/io/DataOutput", "writeBoolean", "(Z)V", &[Value::R(s0a.clone()), Value::I(s1i)])?;
s0a = l1a.clone();
s1a = l2a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m11, &[Value::R(s0a.clone()), Value::R(s1a.clone())]))?;
s0a = l1a.clone();
rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m12, &[Value::R(s0a.clone())]))?;
return Ok(Value::Void);
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m16(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut l3a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m13, &[Value::R(s0a.clone())]))?.r();
l2a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "END_MARKER", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 13; continue 'run; }
pc = 12; continue 'run;
}
12 => {
return Ok(Value::Void);
}
13 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0a = rt.enter(crate::m0_com_typesafe_config::c139::m17, &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
l3a = s0a.take();
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_VALUE", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 38; continue 'run; }
pc = 26; continue 'run;
}
26 => {
s0a = l0a.clone();
s1a = l3a.clone();
s2a = None;
s1a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m10, &[Value::R(s1a.clone()), Value::R(s2a.clone())]))?.r();
rt.put_field("com/typesafe/config/impl/SerializedConfigValue", "value", &s0a, Value::R(s1a.clone()))?;
pc = 55; continue 'run;
}
38 => {
s0a = l2a.clone();
s1a = rt.get_static("com/typesafe/config/impl/SerializedConfigValue$SerializedField", "ROOT_WAS_CONFIG", "Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;")?.r();
if !Rt::strings_equal(&s0a, &s1a) { pc = 55; continue 'run; }
pc = 45; continue 'run;
}
45 => {
s0a = l0a.clone();
s1a = l3a.clone();
s1i = rt.invoke(Call::Interface, "java/io/DataInput", "readBoolean", "()Z", &[Value::R(s1a.clone())])?.i();
rt.put_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", &s0a, Value::I(s1i))?;
pc = 55; continue 'run;
}
55 => {
pc = 0; continue 'run;
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m17(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut l2a: Ref = None;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut s4a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = l1a.clone();
s0i = rt.invoke(Call::Interface, "java/io/ObjectInput", "readInt", "()I", &[Value::R(s0a.clone())])?.i();
s0a = rt.new_array(b'B', s0i)?;
l2a = s0a.take();
s0a = l1a.clone();
s1a = l2a.clone();
rt.invoke(Call::Interface, "java/io/ObjectInput", "readFully", "([B)V", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?;
s0a = rt.new_object("java/io/DataInputStream")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/io/ByteArrayInputStream")?;
s3a = s2a.clone(); 
s4a = l2a.clone();
rt.invoke(Call::Special, "java/io/ByteArrayInputStream", "<init>", "([B)V", &[Value::R(s3a.clone()), Value::R(s4a.clone())])?;
rt.invoke(Call::Special, "java/io/DataInputStream", "<init>", "(Ljava/io/InputStream;)V", &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m18(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s2a: Ref = None;
let mut s3a: Ref = None;
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("com/typesafe/config/ConfigException$BugOrBroken")?;
s1a = s0a.clone(); 
s2a = rt.new_object("java/lang/StringBuilder")?;
s3a = s2a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s3a.clone())])?;
s3a = Some(Obj::class("com/typesafe/config/impl/SerializedConfigValue"));
s3a = rt.invoke(Call::Virtual, "java/lang/Class", "getName", "()Ljava/lang/String;", &[Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s3a = Some(rt.intern(" should not exist outside of serialization"));
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s2a.clone()), Value::R(s3a.clone())])?.r();
s2a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s2a.clone())])?.r();
rt.enter(crate::m0_com_typesafe_config::c5::m1, &[Value::R(s1a.clone()), Value::R(s2a.clone())])?;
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
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m18, &[]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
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
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m18, &[]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m21(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1a: Ref = None;
let mut s0a: Ref = None;
    l0a = args.first().and_then(Value::r);
    l1a = args.get(1).map_or(None, |value| value.r());
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.init("com/typesafe/config/impl/SerializedConfigValue").and_then(|()| rt.enter(crate::m0_com_typesafe_config::c139::m18, &[]))?.r();
let thrown = rt.throw_ref(s0a.take()); { return Err(thrown); }
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m22(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut s0a: Ref = None;
let mut s1a: Ref = None;
let mut s1i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0a = rt.new_object("java/lang/StringBuilder")?;
s1a = s0a.clone(); 
rt.invoke(Call::Special, "java/lang/StringBuilder", "<init>", "()V", &[Value::R(s1a.clone())])?;
s1a = l0a.clone();
s1a = rt.invoke(Call::Virtual, "java/lang/Object", "getClass", "()Ljava/lang/Class;", &[Value::R(s1a.clone())])?.r();
s1a = rt.invoke(Call::Virtual, "java/lang/Class", "getSimpleName", "()Ljava/lang/String;", &[Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern("(value="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s1a)?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/Object;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = Some(rt.intern(",wasConfig="));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s1a = l0a.clone();
s1i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s1a)?.i();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Z)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::I(s1i)])?.r();
s1a = Some(rt.intern(")"));
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "append", "(Ljava/lang/String;)Ljava/lang/StringBuilder;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
s0a = rt.invoke(Call::Virtual, "java/lang/StringBuilder", "toString", "()Ljava/lang/String;", &[Value::R(s0a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m23(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = l1a.clone();
s0i = i32::from(rt.instance_of(&s0a, "com/typesafe/config/impl/SerializedConfigValue"));
if s0i == 0 { pc = 52; continue 'run; }
pc = 7; continue 'run;
}
7 => {
s0a = l0a.clone();
s1a = l1a.clone();
s0i = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue", "canEqual", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 15; continue 'run;
}
15 => {
s0a = l0a.clone();
s0i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s0a)?.i();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SerializedConfigValue")?;
s1i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s1a)?.i();
if s0i != s1i { pc = 50; continue 'run; }
pc = 29; continue 'run;
}
29 => {
s0a = l0a.clone();
s0a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s0a)?.r();
s1a = l1a.clone();
s1a = rt.check_cast(s1a.take(), "com/typesafe/config/impl/SerializedConfigValue")?;
s1a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s1a)?.r();
s0i = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.i();
if s0i == 0 { pc = 50; continue 'run; }
pc = 46; continue 'run;
}
46 => {
s0i = 1i32;
pc = 51; continue 'run;
}
50 => {
s0i = 0i32;
pc = 51; continue 'run;
}
51 => {
return Ok(Value::I(s0i));
}
52 => {
s0i = 0i32;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m24(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
let mut l0a: Ref = None;
let mut l1i: i32 = 0i32;
let mut s0a: Ref = None;
let mut s0i: i32 = 0i32;
let mut s1i: i32 = 0i32;
let mut s2a: Ref = None;
let mut s2i: i32 = 0i32;
    l0a = args.first().and_then(Value::r);
let mut pc: u32 = 0;
'run: loop {
match pc {
0 => {
s0i = 41i32;
s1i = 41i32;
s2a = l0a.clone();
s2a = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "value", "Lcom/typesafe/config/ConfigValue;", &s2a)?.r();
s2i = rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::R(s2a.clone())])?.i();
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = 41i32;
s1i = l1i;
s2a = l0a.clone();
s2i = rt.get_field("com/typesafe/config/impl/SerializedConfigValue", "wasConfig", "Z", &s2a)?.i();
if s2i == 0 { pc = 28; continue 'run; }
pc = 24; continue 'run;
}
24 => {
s2i = 1i32;
pc = 29; continue 'run;
}
28 => {
s2i = 0i32;
pc = 29; continue 'run;
}
29 => {
s1i = s1i.wrapping_add(s2i);
s0i = s0i.wrapping_mul(s1i);
l1i = s0i;
s0i = l1i;
return Ok(Value::I(s0i));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub fn m25(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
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
s0a = rt.invoke(Call::Virtual, "com/typesafe/config/impl/SerializedConfigValue", "newCopy", "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SerializedConfigValue;", &[Value::R(s0a.clone()), Value::R(s1a.clone())])?.r();
return Ok(Value::R(s0a.clone()));
}
_ => return Err(rt.unsupported("a jump to an unknown offset")),
}
}
}

pub static CLASS: ClassInfo = ClassInfo {
    name: "com/typesafe/config/impl/SerializedConfigValue",
    super_name: "com/typesafe/config/impl/AbstractConfigValue",
    interfaces: &["java/io/Externalizable"],
    is_interface: false,
    methods: &[
        MethodInfo { name: "<init>", descriptor: "()V", is_static: false, code: Some(m0 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/ConfigValue;)V", is_static: false, code: Some(m1 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "<init>", descriptor: "(Lcom/typesafe/config/Config;)V", is_static: false, code: Some(m2 as MethodFn), subscribes: None, meta: Meta { access: 0x0, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readResolve", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m3 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeOriginField", descriptor: "(Ljava/io/DataOutput;Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;Ljava/lang/Object;)V", is_static: true, code: Some(m4 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeOrigin", descriptor: "(Ljava/io/DataOutput;Lcom/typesafe/config/impl/SimpleConfigOrigin;Lcom/typesafe/config/impl/SimpleConfigOrigin;)V", is_static: true, code: Some(m5 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readOrigin", descriptor: "(Ljava/io/DataInput;Lcom/typesafe/config/impl/SimpleConfigOrigin;)Lcom/typesafe/config/impl/SimpleConfigOrigin;", is_static: true, code: Some(m6 as MethodFn), subscribes: None, meta: Meta { access: 0x8, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeValueData", descriptor: "(Ljava/io/DataOutput;Lcom/typesafe/config/ConfigValue;)V", is_static: true, code: Some(m7 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readValueData", descriptor: "(Ljava/io/DataInput;Lcom/typesafe/config/impl/SimpleConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m8 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeValue", descriptor: "(Ljava/io/DataOutput;Lcom/typesafe/config/ConfigValue;Lcom/typesafe/config/impl/SimpleConfigOrigin;)V", is_static: true, code: Some(m9 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readValue", descriptor: "(Ljava/io/DataInput;Lcom/typesafe/config/impl/SimpleConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: true, code: Some(m10 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeField", descriptor: "(Ljava/io/DataOutput;Lcom/typesafe/config/impl/SerializedConfigValue$FieldOut;)V", is_static: true, code: Some(m11 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeEndMarker", descriptor: "(Ljava/io/DataOutput;)V", is_static: true, code: Some(m12 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readCode", descriptor: "(Ljava/io/DataInput;)Lcom/typesafe/config/impl/SerializedConfigValue$SerializedField;", is_static: true, code: Some(m13 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "skipField", descriptor: "(Ljava/io/DataInput;)V", is_static: true, code: Some(m14 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "writeExternal", descriptor: "(Ljava/io/ObjectOutput;)V", is_static: false, code: Some(m15 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "readExternal", descriptor: "(Ljava/io/ObjectInput;)V", is_static: false, code: Some(m16 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "fieldIn", descriptor: "(Ljava/io/ObjectInput;)Ljava/io/DataInput;", is_static: false, code: Some(m17 as MethodFn), subscribes: None, meta: Meta { access: 0x2, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "shouldNotBeUsed", descriptor: "()Lcom/typesafe/config/ConfigException;", is_static: true, code: Some(m18 as MethodFn), subscribes: None, meta: Meta { access: 0xa, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "valueType", descriptor: "()Lcom/typesafe/config/ConfigValueType;", is_static: false, code: Some(m19 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "unwrapped", descriptor: "()Ljava/lang/Object;", is_static: false, code: Some(m20 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/SerializedConfigValue;", is_static: false, code: Some(m21 as MethodFn), subscribes: None, meta: Meta { access: 0x4, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "toString", descriptor: "()Ljava/lang/String;", is_static: false, code: Some(m22 as MethodFn), subscribes: None, meta: Meta { access: 0x11, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "equals", descriptor: "(Ljava/lang/Object;)Z", is_static: false, code: Some(m23 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "hashCode", descriptor: "()I", is_static: false, code: Some(m24 as MethodFn), subscribes: None, meta: Meta { access: 0x1, signature: None, annotations: &[] }, default: None },
        MethodInfo { name: "newCopy", descriptor: "(Lcom/typesafe/config/ConfigOrigin;)Lcom/typesafe/config/impl/AbstractConfigValue;", is_static: false, code: Some(m25 as MethodFn), subscribes: None, meta: Meta { access: 0x1044, signature: None, annotations: &[] }, default: None },
    ],
    fields: &[FieldInfo { name: "serialVersionUID", descriptor: "J", is_static: true, constant: Some(Constant::Long(1)), meta: Meta { access: 0x1a, signature: None, annotations: &[] } }, FieldInfo { name: "value", descriptor: "Lcom/typesafe/config/ConfigValue;", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }, FieldInfo { name: "wasConfig", descriptor: "Z", is_static: false, constant: None, meta: Meta { access: 0x2, signature: None, annotations: &[] } }],
    annotations: &[],
    meta: Meta { access: 0x20, signature: None, annotations: &[] },
    record: &[],
};
