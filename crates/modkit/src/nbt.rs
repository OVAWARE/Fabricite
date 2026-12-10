//! NBT files for converted mods.
//!
//! The NBT classes themselves (`CompoundTag`, `ListTag`, `NbtOps`, ...) are vanilla's own code, converted by
//! calcite-modport along with the mods, so tags behave exactly as in the game. Only `NbtIo`'s file access is native:
//! it turns the converted tag objects into Calcite's NBT, and back, and uses Calcite's NBT reader and writer.

use std::io::{Read, Write};

use calcite_nbt::{Accounter, Compound, Tag};

use crate::class::JResult;
use crate::jdk::{Native, string};
use crate::rt::{Call, Rt};
use crate::value::{Array, Kind, Obj, Value};

const PACKAGE: &str = "net/minecraft/nbt/";

fn field(obj: &Obj, name: &str) -> Value {
    match &*obj.borrow() {
        Kind::Instance { fields, .. } => fields.iter().find(|(field, _)| *field == name).map(|(_, value)| value.clone()).unwrap_or_default(),
        _ => Value::Void,
    }
}

fn class_of(obj: &Obj) -> Option<&'static str> {
    match &*obj.borrow() {
        Kind::Instance { class, .. } => Some(class.name),
        _ => None,
    }
}

fn not_a_tag(rt: &Rt<'_>, what: &str) -> crate::rt::Thrown {
    rt.throwable("java/lang/IllegalArgumentException", Some(format!("not an NBT tag: {what}")))
}

/// A converted tag object as Calcite NBT; `None` for the end tag.
pub fn to_tag(rt: &mut Rt<'_>, value: &Value) -> JResult<Option<Tag>> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let class = class_of(&obj).ok_or_else(|| not_a_tag(rt, &rt.class_name(&obj)))?;
    let simple = class.strip_prefix(PACKAGE).ok_or_else(|| not_a_tag(rt, class))?;
    let inner = field(&obj, if simple.ends_with("ArrayTag") { "data" } else { "value" });
    Ok(Some(match simple {
        "EndTag" => return Ok(None),
        "ByteTag" => Tag::Byte(inner.i() as i8),
        "ShortTag" => Tag::Short(inner.i() as i16),
        "IntTag" => Tag::Int(inner.i()),
        "LongTag" => Tag::Long(inner.j()),
        "FloatTag" => Tag::Float(inner.f()),
        "DoubleTag" => Tag::Double(inner.d()),
        "StringTag" => Tag::String(inner.r().map(|text| crate::jdk::text_of(rt, &text)).unwrap_or_default()),
        "ByteArrayTag" | "IntArrayTag" | "LongArrayTag" => {
            let array = inner.r().ok_or_else(|| rt.null_pointer())?;
            let array = array.borrow();
            match (&*array, simple) {
                (Kind::Array(Array::Byte(bytes)), "ByteArrayTag") => Tag::ByteArray(bytes.clone()),
                (Kind::Array(Array::Int(ints)), "IntArrayTag") => Tag::IntArray(ints.clone()),
                (Kind::Array(Array::Long(longs)), "LongArrayTag") => Tag::LongArray(longs.clone()),
                _ => return Err(not_a_tag(rt, simple)),
            }
        }
        "ListTag" => {
            let items = collection(&field(&obj, "list"));
            let mut tags = Vec::with_capacity(items.len());
            for item in &items {
                tags.extend(to_tag(rt, item)?);
            }
            Tag::List(tags)
        }
        "CompoundTag" => Tag::Compound(to_compound(rt, &obj)?),
        _ => return Err(not_a_tag(rt, class)),
    }))
}

fn to_compound(rt: &mut Rt<'_>, obj: &Obj) -> JResult<Compound> {
    let entries = match field(obj, "tags").r() {
        Some(map) => match &*map.borrow() {
            Kind::Map(entries) => entries.to_vec(),
            _ => Vec::new(),
        },
        None => Vec::new(),
    };
    let mut compound = Compound::new();
    for (key, value) in entries {
        let key = key.r().map(|key| crate::jdk::text_of(rt, &key)).unwrap_or_default();
        if let Some(tag) = to_tag(rt, &value)? {
            compound.insert(key, tag);
        }
    }
    Ok(compound)
}

fn collection(value: &Value) -> Vec<Value> {
    match value.r() {
        Some(obj) => match &*obj.borrow() {
            Kind::List(items) => items.clone(),
            _ => Vec::new(),
        },
        None => Vec::new(),
    }
}

fn construct(rt: &mut Rt<'_>, class: &'static str, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let obj = rt.new_object(class)?;
    let mut full = vec![Value::R(obj.clone())];
    full.extend_from_slice(args);
    rt.invoke(Call::Special, class, "<init>", descriptor, &full)?;
    Ok(Value::R(obj))
}

/// Calcite NBT as converted tag objects, built through vanilla's own constructors and factories.
pub fn from_tag(rt: &mut Rt<'_>, tag: &Tag) -> JResult<Value> {
    let factory = |rt: &mut Rt<'_>, class: &'static str, descriptor: &'static str, value: Value| rt.invoke(Call::Static, class, "valueOf", descriptor, &[value]);
    match tag {
        Tag::Byte(value) => factory(rt, "net/minecraft/nbt/ByteTag", "(B)Lnet/minecraft/nbt/ByteTag;", Value::I(i32::from(*value))),
        Tag::Short(value) => factory(rt, "net/minecraft/nbt/ShortTag", "(S)Lnet/minecraft/nbt/ShortTag;", Value::I(i32::from(*value))),
        Tag::Int(value) => factory(rt, "net/minecraft/nbt/IntTag", "(I)Lnet/minecraft/nbt/IntTag;", Value::I(*value)),
        Tag::Long(value) => factory(rt, "net/minecraft/nbt/LongTag", "(J)Lnet/minecraft/nbt/LongTag;", Value::J(*value)),
        Tag::Float(value) => factory(rt, "net/minecraft/nbt/FloatTag", "(F)Lnet/minecraft/nbt/FloatTag;", Value::F(*value)),
        Tag::Double(value) => factory(rt, "net/minecraft/nbt/DoubleTag", "(D)Lnet/minecraft/nbt/DoubleTag;", Value::D(*value)),
        Tag::String(text) => factory(rt, "net/minecraft/nbt/StringTag", "(Ljava/lang/String;)Lnet/minecraft/nbt/StringTag;", string(text)),
        Tag::ByteArray(bytes) => construct(rt, "net/minecraft/nbt/ByteArrayTag", "([B)V", &[Value::of(Obj::new(Kind::Array(Array::Byte(bytes.clone()))))]),
        Tag::IntArray(ints) => construct(rt, "net/minecraft/nbt/IntArrayTag", "([I)V", &[Value::of(Obj::new(Kind::Array(Array::Int(ints.clone()))))]),
        Tag::LongArray(longs) => construct(rt, "net/minecraft/nbt/LongArrayTag", "([J)V", &[Value::of(Obj::new(Kind::Array(Array::Long(longs.clone()))))]),
        Tag::List(items) => {
            let list = construct(rt, "net/minecraft/nbt/ListTag", "()V", &[])?;
            for item in items {
                let item = from_tag(rt, item)?;
                rt.invoke(Call::Virtual, "net/minecraft/nbt/ListTag", "add", "(Ljava/lang/Object;)Z", &[list.clone(), item])?;
            }
            Ok(list)
        }
        Tag::Compound(compound) => from_compound(rt, compound),
    }
}

fn from_compound(rt: &mut Rt<'_>, compound: &Compound) -> JResult<Value> {
    let out = construct(rt, "net/minecraft/nbt/CompoundTag", "()V", &[])?;
    for (key, tag) in compound.iter() {
        let tag = from_tag(rt, tag)?;
        rt.invoke(Call::Virtual, "net/minecraft/nbt/CompoundTag", "put", "(Ljava/lang/String;Lnet/minecraft/nbt/Tag;)Lnet/minecraft/nbt/Tag;", &[out.clone(), string(key), tag])?;
    }
    Ok(out)
}

fn read_file(rt: &mut Rt<'_>, path: &Value, compressed: bool) -> JResult<Value> {
    let path = crate::io::path_of(rt, path)?;
    let raw = std::fs::read(&path).map_err(|error| crate::io::io_error(rt, &path, &error))?;
    let bytes = if compressed {
        let mut inflated = Vec::new();
        flate2::read::GzDecoder::new(raw.as_slice()).read_to_end(&mut inflated).map_err(|error| crate::io::io_error(rt, &path, &error))?;
        inflated
    } else {
        raw
    };
    let compound = calcite_nbt::read_named(&bytes, &mut Accounter::unlimited()).map_err(|error| rt.throwable("java/io/IOException", Some(format!("{}: {error:?}", path.display()))))?;
    from_compound(rt, &compound)
}

fn write_file(rt: &mut Rt<'_>, tag: &Value, path: &Value, compressed: bool) -> JResult<Value> {
    let path = crate::io::path_of(rt, path)?;
    let obj = tag.r().ok_or_else(|| rt.null_pointer())?;
    let compound = to_compound(rt, &obj)?;
    let mut bytes = Vec::new();
    calcite_nbt::write_named(&compound, &mut bytes);
    let data = if compressed {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&bytes).and_then(|()| encoder.finish()).map_err(|error| crate::io::io_error(rt, &path, &error))?
    } else {
        bytes
    };
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|error| crate::io::io_error(rt, parent, &error))?;
    }
    std::fs::write(&path, data).map_err(|error| crate::io::io_error(rt, &path, &error))?;
    Ok(Value::Void)
}

fn nbt_error(rt: &Rt<'_>, error: &calcite_nbt::NbtError) -> crate::Thrown {
    rt.throwable("java/io/IOException", Some(format!("{error:?}")))
}

/// Reads a named tag (type, name, payload) from a stream, moving it past exactly what was read.
fn read_named_tag(rt: &mut Rt<'_>, stream: &Value) -> JResult<Option<Tag>> {
    let rest = crate::bytes::peek_rest(rt, stream)?;
    let Some(&type_id) = rest.first() else {
        return Err(rt.throwable("java/io/EOFException", None));
    };
    if type_id == 0 {
        crate::bytes::advance(stream, 1);
        return Ok(None);
    }
    if rest.len() < 3 {
        return Err(rt.throwable("java/io/EOFException", None));
    }
    let name_length = usize::from(u16::from_be_bytes([rest[1], rest[2]]));
    let payload = 3 + name_length;
    if rest.len() < payload {
        return Err(rt.throwable("java/io/EOFException", None));
    }
    let mut unnamed = vec![type_id];
    unnamed.extend_from_slice(&rest[payload..]);
    let (tag, consumed) = calcite_nbt::read_any_prefix(&unnamed, &mut Accounter::unlimited()).map_err(|error| nbt_error(rt, &error))?;
    crate::bytes::advance(stream, payload + consumed - 1);
    Ok(tag)
}

fn read_stream(rt: &mut Rt<'_>, stream: &Value) -> JResult<Value> {
    match read_named_tag(rt, stream)? {
        Some(Tag::Compound(compound)) => from_compound(rt, &compound),
        _ => Err(rt.throwable("java/io/IOException", Some("Root tag must be a named compound tag".to_owned()))),
    }
}

fn write_stream(rt: &mut Rt<'_>, tag: &Value, stream: &Value, compressed: bool) -> JResult<Value> {
    let obj = tag.r().ok_or_else(|| rt.null_pointer())?;
    let compound = to_compound(rt, &obj)?;
    let mut bytes = Vec::new();
    calcite_nbt::write_named(&compound, &mut bytes);
    if compressed {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        bytes = encoder.write_all(&bytes).and_then(|()| encoder.finish()).map_err(|error| rt.throwable("java/io/IOException", Some(error.to_string())))?;
    }
    crate::bytes::write_all(rt, stream, &bytes)?;
    Ok(Value::Void)
}

/// `NbtIo`: reading and writing files and streams, compressed (gzip) or not.
pub fn nbt_io_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("read", "(Ljava/io/DataInput;)Lnet/minecraft/nbt/CompoundTag;" | "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;") => |rt, _, args| read_stream(rt, &args[0]),
        ("readCompressed", "(Ljava/io/InputStream;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;") => |rt, _, args| {
            let compressed = crate::bytes::take_rest(rt, &args[0])?;
            let mut inflated = Vec::new();
            flate2::read::GzDecoder::new(compressed.as_slice()).read_to_end(&mut inflated).map_err(|error| rt.throwable("java/util/zip/ZipException", Some(error.to_string())))?;
            read_stream(rt, &crate::bytes::input(inflated))
        },
        ("readAnyTag", "(Ljava/io/DataInput;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/Tag;") => |rt, _, args| match read_named_tag(rt, &args[0])? {
            Some(tag) => from_tag(rt, &tag),
            None => rt.get_static("net/minecraft/nbt/EndTag", "INSTANCE", "Lnet/minecraft/nbt/EndTag;"),
        },
        ("write", "(Lnet/minecraft/nbt/CompoundTag;Ljava/io/DataOutput;)V") => |rt, _, args| write_stream(rt, &args[0], &args[1], false),
        ("writeCompressed", "(Lnet/minecraft/nbt/CompoundTag;Ljava/io/OutputStream;)V") => |rt, _, args| write_stream(rt, &args[0], &args[1], true),
        ("writeUnnamedTagWithFallback" | "writeUnnamedTag", "(Lnet/minecraft/nbt/Tag;Ljava/io/DataOutput;)V") => |rt, _, args| {
            let tag = to_tag(rt, &args[0])?;
            let mut bytes = Vec::new();
            calcite_nbt::write_any(tag.as_ref(), &mut bytes);
            crate::bytes::write_all(rt, &args[1], &bytes)?;
            Ok(Value::Void)
        },
        ("readCompressed", "(Ljava/nio/file/Path;Lnet/minecraft/nbt/NbtAccounter;)Lnet/minecraft/nbt/CompoundTag;") => |rt, _, args| read_file(rt, &args[0], true),
        ("read", "(Ljava/nio/file/Path;)Lnet/minecraft/nbt/CompoundTag;") => |rt, _, args| read_file(rt, &args[0], false),
        ("writeCompressed", "(Lnet/minecraft/nbt/CompoundTag;Ljava/nio/file/Path;)V") => |rt, _, args| write_file(rt, &args[0], &args[1], true),
        ("write", "(Lnet/minecraft/nbt/CompoundTag;Ljava/nio/file/Path;)V") => |rt, _, args| write_file(rt, &args[0], &args[1], false),
        _ => return None,
    };
    Some(native)
}
