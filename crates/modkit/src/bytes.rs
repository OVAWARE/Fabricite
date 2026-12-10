//! Byte streams: `InputStream` and `OutputStream` and their families (`FileInputStream`, `ByteArrayInputStream`,
//! `BufferedInputStream`, `DataInputStream`, `GZIPInputStream`, `InflaterInputStream`, and the output forms), with
//! `DataInput` and `DataOutput`.
//!
//! An input stream holds its bytes and a position. A wrapping stream (`DataInputStream` around a file stream) reads
//! through the stream it wraps, so both see the same position, as in Java. A decompressing stream inflates what its
//! source has left when it is made.
//!
//! An output stream collects bytes. A file stream writes them to its file on `flush` and `close`; a wrapping stream
//! passes writes to the stream it wraps; a compressing stream keeps its bytes until `finish` or `close` and then
//! writes them compressed. A mod's own stream class gets bytes through its `write(byte[], int, int)`.

use std::io::{Read, Write};
use std::path::PathBuf;

use crate::class::JResult;
use crate::jdk::{Native, boolean, string};
use crate::rt::{Call, Rt};
use crate::value::{Array, Kind, Obj, Value};

/// How an output stream changes the bytes it is given before they reach the stream it wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Plain,
    Gzip,
    /// zlib (`DeflaterOutputStream` with a default `Deflater`).
    Zlib,
    /// Raw deflate (`Deflater` made with `nowrap`).
    Deflate,
}

fn class_of(obj: &Obj, fallback: &str) -> String {
    match &*obj.borrow() {
        Kind::Uninit(class) => class.clone(),
        _ => fallback.to_owned(),
    }
}

fn this(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())
}

fn eof(rt: &Rt<'_>) -> crate::Thrown {
    rt.throwable("java/io/EOFException", None)
}

fn bytes_of(rt: &Rt<'_>, value: &Value) -> JResult<Obj> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    if !matches!(&*obj.borrow(), Kind::Array(Array::Byte(_))) {
        return Err(rt.throwable("java/lang/ClassCastException", Some("not a byte[]".to_owned())));
    }
    Ok(obj)
}

fn byte_array(data: Vec<u8>) -> Value {
    Value::of(Obj::new(Kind::Array(Array::Byte(data.into_iter().map(|byte| byte as i8).collect()))))
}

/// The bytes of a stream the JDK does not own (a mod's `InputStream`), read to the end through its `read()`.
fn drain_instance(rt: &mut Rt<'_>, stream: &Value) -> JResult<Vec<u8>> {
    let mut data = Vec::new();
    loop {
        let byte = rt.invoke(Call::Virtual, "java/io/InputStream", "read", "()I", std::slice::from_ref(stream))?.i();
        if byte < 0 {
            break;
        }
        data.push(byte as u8);
    }
    Ok(data)
}

// ---------------------------------------------------------------------------------------------------------------
// Input

/// The stream that holds the bytes: a wrapper reads through the stream it wraps.
fn source(obj: &Obj) -> Obj {
    let mut current = obj.clone();
    loop {
        let next = match &*current.borrow() {
            Kind::InBytes { inner: Some(inner), .. } => inner.clone(),
            _ => break,
        };
        current = next;
    }
    current
}

/// Takes what a stream has left: its bytes from the position on, leaving it at the end.
pub fn take_rest(rt: &mut Rt<'_>, stream: &Value) -> JResult<Vec<u8>> {
    let obj = stream.r().ok_or_else(|| rt.null_pointer())?;
    if matches!(&*obj.borrow(), Kind::Instance { .. }) {
        return drain_instance(rt, stream);
    }
    let held = source(&obj);
    let rest = match &mut *held.borrow_mut() {
        Kind::InBytes { data, at, .. } => {
            let rest = data[(*at).min(data.len())..].to_vec();
            *at = data.len();
            rest
        }
        Kind::Reader { text, at, .. } => {
            let rest = String::from_utf16_lossy(&text[(*at).min(text.len())..]).into_bytes();
            *at = text.len();
            rest
        }
        _ => Vec::new(),
    };
    Ok(rest)
}

/// What a stream has left, without moving it (a mod's own stream is read to the end, as there is no going back).
pub fn peek_rest(rt: &mut Rt<'_>, stream: &Value) -> JResult<Vec<u8>> {
    let obj = stream.r().ok_or_else(|| rt.null_pointer())?;
    if matches!(&*obj.borrow(), Kind::Instance { .. }) {
        return drain_instance(rt, stream);
    }
    let held = source(&obj);
    let rest = match &*held.borrow() {
        Kind::InBytes { data, at, .. } => data[(*at).min(data.len())..].to_vec(),
        _ => Vec::new(),
    };
    Ok(rest)
}

/// Moves a stream on by `count` bytes.
pub fn advance(stream: &Value, count: usize) {
    if let Some(obj) = stream.r() {
        let held = source(&obj);
        if let Kind::InBytes { data, at, .. } = &mut *held.borrow_mut() {
            *at = (*at + count).min(data.len());
        }
    }
}

/// What a stream or reader has left, as text (UTF-8 for bytes), leaving it at the end.
pub fn take_text(rt: &mut Rt<'_>, stream: &Value) -> JResult<String> {
    Ok(String::from_utf8_lossy(&take_rest(rt, stream)?).into_owned())
}

/// A new input stream over bytes.
pub fn input(data: Vec<u8>) -> Value {
    Value::of(Obj::new(Kind::InBytes { class: "java/io/ByteArrayInputStream".to_owned(), data, at: 0, mark: 0, inner: None }))
}

/// Reads up to `wanted` bytes from a stream.
fn read_some(rt: &mut Rt<'_>, stream: &Value, wanted: usize) -> JResult<Option<Vec<u8>>> {
    let obj = stream.r().ok_or_else(|| rt.null_pointer())?;
    if matches!(&*obj.borrow(), Kind::Instance { .. }) {
        // A mod's own stream with only read(): byte by byte, as InputStream's own read(byte[], int, int) does.
        let mut out = Vec::new();
        while out.len() < wanted {
            let byte = rt.invoke(Call::Virtual, "java/io/InputStream", "read", "()I", std::slice::from_ref(stream))?.i();
            if byte < 0 {
                break;
            }
            out.push(byte as u8);
        }
        return Ok(if out.is_empty() && wanted > 0 { None } else { Some(out) });
    }
    let held = source(&obj);
    // A stream over text (from code that made it before byte streams existed): its rest as UTF-8 bytes.
    let text = match &*held.borrow() {
        Kind::Reader { text, at, .. } => Some(String::from_utf16_lossy(&text[(*at).min(text.len())..])),
        _ => None,
    };
    if let Some(text) = text {
        held.replace(Kind::InBytes { class: "java/io/InputStream".to_owned(), data: text.into_bytes(), at: 0, mark: 0, inner: None });
    }
    let mut held = held.borrow_mut();
    match &mut *held {
        Kind::InBytes { data, at, .. } => {
            if *at >= data.len() && wanted > 0 {
                return Ok(None);
            }
            let end = (*at + wanted).min(data.len());
            let out = data[*at..end].to_vec();
            *at = end;
            Ok(Some(out))
        }
        _ => Err(rt.throwable("java/io/IOException", Some("not an input stream".to_owned()))),
    }
}

fn read_exact(rt: &mut Rt<'_>, args: &[Value], count: usize) -> JResult<Vec<u8>> {
    match read_some(rt, &args[0], count)? {
        Some(bytes) if bytes.len() == count => Ok(bytes),
        _ => Err(eof(rt)),
    }
}

/// Copies bytes into `array[offset..offset + length]`, returning how many were read (-1 at the end).
fn read_into(rt: &mut Rt<'_>, args: &[Value], fully: bool) -> JResult<Value> {
    let array = bytes_of(rt, &args[1])?;
    let size = match &*array.borrow() {
        Kind::Array(Array::Byte(bytes)) => bytes.len(),
        _ => 0,
    };
    let (offset, length) = if args.len() > 3 { (args[2].i(), args[3].i()) } else { (0, size as i32) };
    if offset < 0 || length < 0 || offset as usize + length as usize > size {
        return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("Range [{offset}, {offset} + {length}) out of bounds for length {size}"))));
    }
    let (offset, length) = (offset as usize, length as usize);
    if length == 0 {
        return Ok(Value::I(0));
    }
    let read = match read_some(rt, &args[0], length)? {
        Some(read) => read,
        None if fully => return Err(eof(rt)),
        None => return Ok(Value::I(-1)),
    };
    if fully && read.len() < length {
        return Err(eof(rt));
    }
    if let Kind::Array(Array::Byte(bytes)) = &mut *array.borrow_mut() {
        for (index, byte) in read.iter().enumerate() {
            bytes[offset + index] = *byte as i8;
        }
    }
    Ok(if fully { Value::Void } else { Value::I(read.len() as i32) })
}

/// Java's modified UTF-8, as `readUTF` and `writeUTF` use it.
pub fn decode_modified_utf8(bytes: &[u8]) -> Option<String> {
    let mut units: Vec<u16> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let first = u16::from(bytes[index]);
        if first < 0x80 {
            units.push(first);
            index += 1;
        } else if first & 0xE0 == 0xC0 {
            let second = u16::from(*bytes.get(index + 1)?);
            units.push(((first & 0x1F) << 6) | (second & 0x3F));
            index += 2;
        } else if first & 0xF0 == 0xE0 {
            let second = u16::from(*bytes.get(index + 1)?);
            let third = u16::from(*bytes.get(index + 2)?);
            units.push(((first & 0x0F) << 12) | ((second & 0x3F) << 6) | (third & 0x3F));
            index += 3;
        } else {
            return None;
        }
    }
    Some(String::from_utf16_lossy(&units))
}

pub fn encode_modified_utf8(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for unit in text.encode_utf16() {
        match unit {
            0x0001..=0x007F => out.push(unit as u8),
            0x0000 | 0x0080..=0x07FF => {
                out.push(0xC0 | (unit >> 6) as u8);
                out.push(0x80 | (unit & 0x3F) as u8);
            }
            _ => {
                out.push(0xE0 | (unit >> 12) as u8);
                out.push(0x80 | ((unit >> 6) & 0x3F) as u8);
                out.push(0x80 | (unit & 0x3F) as u8);
            }
        }
    }
    out
}

fn inflate(rt: &Rt<'_>, compressed: &[u8], codec: Codec) -> JResult<Vec<u8>> {
    let mut out = Vec::new();
    let result = match codec {
        Codec::Gzip => flate2::read::MultiGzDecoder::new(compressed).read_to_end(&mut out),
        Codec::Zlib => flate2::read::ZlibDecoder::new(compressed).read_to_end(&mut out),
        Codec::Deflate => flate2::read::DeflateDecoder::new(compressed).read_to_end(&mut out),
        Codec::Plain => {
            out.extend_from_slice(compressed);
            Ok(out.len())
        }
    };
    match result {
        Ok(_) => Ok(out),
        Err(error) => Err(rt.throwable("java/util/zip/ZipException", Some(error.to_string()))),
    }
}

fn deflate(rt: &Rt<'_>, plain: &[u8], codec: Codec) -> JResult<Vec<u8>> {
    let written = match codec {
        Codec::Gzip => {
            let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(plain).and_then(|()| encoder.finish())
        }
        Codec::Zlib => {
            let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(plain).and_then(|()| encoder.finish())
        }
        Codec::Deflate => {
            let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(plain).and_then(|()| encoder.finish())
        }
        Codec::Plain => Ok(plain.to_vec()),
    };
    written.map_err(|error| rt.throwable("java/io/IOException", Some(error.to_string())))
}

/// Whether an `Inflater`/`Deflater` argument asks for raw deflate (`nowrap`).
fn nowrap(value: Option<&Value>) -> bool {
    value.and_then(Value::r).is_some_and(|obj| matches!(&*obj.borrow(), Kind::Opaque(name) if name.ends_with(":nowrap")))
}

pub fn input_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "()V") => |rt, _, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/io/InputStream");
            obj.replace(Kind::InBytes { class, data: Vec::new(), at: 0, mark: 0, inner: None });
            Ok(Value::Void)
        },
        ("<init>", "([B)V" | "([BII)V") => |rt, _, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/io/ByteArrayInputStream");
            let array = bytes_of(rt, &args[1])?;
            let mut data: Vec<u8> = match &*array.borrow() {
                Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                _ => Vec::new(),
            };
            let at = if args.len() > 3 {
                let offset = (args[2].i().max(0) as usize).min(data.len());
                data.truncate((offset + args[3].i().max(0) as usize).min(data.len()));
                offset
            } else {
                0
            };
            obj.replace(Kind::InBytes { class, data, at, mark: at, inner: None });
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, descriptor, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/io/InputStream");
            let inner = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let codec = match class.as_str() {
                "java/util/zip/GZIPInputStream" => Codec::Gzip,
                "java/util/zip/InflaterInputStream" => if nowrap(args.get(2)) { Codec::Deflate } else { Codec::Zlib },
                _ => Codec::Plain,
            };
            let kind = if codec != Codec::Plain {
                let compressed = take_rest(rt, &args[1])?;
                Kind::InBytes { class, data: inflate(rt, &compressed, codec)?, at: 0, mark: 0, inner: None }
            } else if matches!(&*inner.borrow(), Kind::InBytes { .. }) {
                Kind::InBytes { class, data: Vec::new(), at: 0, mark: 0, inner: Some(inner) }
            } else if matches!(&*inner.borrow(), Kind::Instance { .. } | Kind::Reader { .. }) {
                Kind::InBytes { class, data: take_rest(rt, &args[1])?, at: 0, mark: 0, inner: None }
            } else {
                // A file, a path or a file name.
                let path = crate::io::path_of(rt, &args[1])?;
                let _ = descriptor;
                let data = std::fs::read(&path).map_err(|error| crate::io::io_error(rt, &path, &error))?;
                Kind::InBytes { class, data, at: 0, mark: 0, inner: None }
            };
            obj.replace(kind);
            Ok(Value::Void)
        },
        ("read", "()I") => |rt, _, args| Ok(Value::I(read_some(rt, &args[0], 1)?.and_then(|bytes| bytes.first().copied()).map_or(-1, i32::from))),
        ("read", _) => |rt, _, args| read_into(rt, args, false),
        ("readFully", _) => |rt, _, args| read_into(rt, args, true),
        ("readNBytes", "([BII)I") => |rt, _, args| {
            let read = read_into(rt, args, false)?.i();
            Ok(Value::I(read.max(0)))
        },
        ("readNBytes", "(I)[B") => |rt, _, args| {
            let wanted = usize::try_from(args[1].i()).map_err(|_| rt.throwable("java/lang/IllegalArgumentException", Some("len < 0".to_owned())))?;
            Ok(byte_array(read_some(rt, &args[0], wanted)?.unwrap_or_default()))
        },
        ("readAllBytes", _) => |rt, _, args| Ok(byte_array(take_rest(rt, &args[0])?)),
        ("transferTo", _) => |rt, _, args| {
            let data = take_rest(rt, &args[0])?;
            let count = data.len() as i64;
            write_all(rt, &args[1], &data)?;
            Ok(Value::J(count))
        },
        ("skip" | "skipNBytes", _) => |rt, descriptor, args| {
            let wanted = args[1].j().max(0) as usize;
            let skipped = read_some(rt, &args[0], wanted)?.map_or(0, |bytes| bytes.len());
            if descriptor.ends_with(")V") {
                if skipped < wanted {
                    return Err(eof(rt));
                }
                return Ok(Value::Void);
            }
            Ok(Value::J(skipped as i64))
        },
        ("skipBytes", _) => |rt, _, args| {
            let wanted = args[1].i().max(0) as usize;
            Ok(Value::I(read_some(rt, &args[0], wanted)?.map_or(0, |bytes| bytes.len()) as i32))
        },
        ("available", _) => |rt, _, args| {
            let obj = this(rt, args)?;
            let held = source(&obj);
            let left = match &*held.borrow() {
                Kind::InBytes { data, at, .. } => data.len().saturating_sub(*at),
                _ => 0,
            };
            Ok(Value::I(left as i32))
        },
        ("close", _) => |_, _, _| Ok(Value::Void),
        ("markSupported", _) => |rt, _, args| {
            let obj = this(rt, args)?;
            let class = match &*obj.borrow() {
                Kind::InBytes { class, .. } => class.clone(),
                _ => String::new(),
            };
            Ok(boolean(matches!(class.as_str(), "java/io/ByteArrayInputStream" | "java/io/BufferedInputStream")))
        },
        ("mark", _) => |rt, _, args| {
            let held = source(&this(rt, args)?);
            if let Kind::InBytes { at, mark, .. } = &mut *held.borrow_mut() {
                *mark = *at;
            }
            Ok(Value::Void)
        },
        ("reset", _) => |rt, _, args| {
            let held = source(&this(rt, args)?);
            if let Kind::InBytes { at, mark, .. } = &mut *held.borrow_mut() {
                *at = *mark;
            }
            Ok(Value::Void)
        },
        ("readBoolean", _) => |rt, _, args| Ok(boolean(read_exact(rt, args, 1)?[0] != 0)),
        ("readByte", _) => |rt, _, args| Ok(Value::I(i32::from(read_exact(rt, args, 1)?[0] as i8))),
        ("readUnsignedByte", _) => |rt, _, args| Ok(Value::I(i32::from(read_exact(rt, args, 1)?[0]))),
        ("readShort", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 2)?;
            Ok(Value::I(i32::from(i16::from_be_bytes([bytes[0], bytes[1]]))))
        },
        ("readUnsignedShort", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 2)?;
            Ok(Value::I(i32::from(u16::from_be_bytes([bytes[0], bytes[1]]))))
        },
        ("readChar", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 2)?;
            Ok(Value::I(i32::from(u16::from_be_bytes([bytes[0], bytes[1]]))))
        },
        ("readInt", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 4)?;
            Ok(Value::I(i32::from_be_bytes(bytes.try_into().unwrap_or([0; 4]))))
        },
        ("readLong", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 8)?;
            Ok(Value::J(i64::from_be_bytes(bytes.try_into().unwrap_or([0; 8]))))
        },
        ("readFloat", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 4)?;
            Ok(Value::F(f32::from_be_bytes(bytes.try_into().unwrap_or([0; 4]))))
        },
        ("readDouble", _) => |rt, _, args| {
            let bytes = read_exact(rt, args, 8)?;
            Ok(Value::D(f64::from_be_bytes(bytes.try_into().unwrap_or([0; 8]))))
        },
        ("readUTF", _) => |rt, _, args| {
            let length = read_exact(rt, args, 2)?;
            let length = usize::from(u16::from_be_bytes([length[0], length[1]]));
            let bytes = read_exact(rt, args, length)?;
            decode_modified_utf8(&bytes).map(string).ok_or_else(|| rt.throwable("java/io/UTFDataFormatException", Some("malformed input".to_owned())))
        },
        ("readLine", _) => |rt, _, args| {
            let mut line = Vec::new();
            loop {
                match read_some(rt, &args[0], 1)? {
                    None if line.is_empty() => return Ok(Value::null()),
                    None => break,
                    Some(byte) if byte.first() == Some(&b'\n') => break,
                    Some(byte) if byte.first() == Some(&b'\r') => {
                        // "\r\n" ends a line as one.
                        let obj = this(rt, args)?;
                        let held = source(&obj);
                        if let Kind::InBytes { data, at, .. } = &mut *held.borrow_mut()
                            && data.get(*at) == Some(&b'\n')
                        {
                            *at += 1;
                        }
                        break;
                    }
                    Some(byte) => line.extend(byte),
                }
            }
            Ok(string(line.iter().map(|byte| char::from(*byte)).collect::<String>()))
        },
        _ => return None,
    };
    let _ = owner;
    Some(native)
}

// ---------------------------------------------------------------------------------------------------------------
// Output

/// A new output stream: to a file, or (with no path) collecting bytes.
pub fn output(path: Option<PathBuf>, append: bool) -> Value {
    Value::of(Obj::new(Kind::OutBytes { class: "java/io/OutputStream".to_owned(), data: Vec::new(), path, append, inner: None, codec: Codec::Plain }))
}

/// The stream that collects a chain's bytes: plain wrappers pass writes to the stream they wrap; a compressing
/// stream keeps its own.
fn sink(obj: &Obj) -> Obj {
    let mut current = obj.clone();
    loop {
        let next = match &*current.borrow() {
            Kind::OutBytes { inner: Some(inner), codec: Codec::Plain, .. } if matches!(&*inner.borrow(), Kind::OutBytes { .. }) => inner.clone(),
            _ => break,
        };
        current = next;
    }
    current
}

/// Writes bytes to any output stream: the JDK's, a mod's own, or a writer (as text).
pub fn write_all(rt: &mut Rt<'_>, stream: &Value, bytes: &[u8]) -> JResult<()> {
    let obj = stream.r().ok_or_else(|| rt.null_pointer())?;
    let kind = match &*obj.borrow() {
        Kind::OutBytes { .. } => 0,
        Kind::Writer { .. } => 1,
        _ => 2,
    };
    match kind {
        0 => {
            let target = sink(&obj);
            // A plain stream around a mod's stream or a writer writes straight through, as DataOutputStream does.
            let through = match &*target.borrow() {
                Kind::OutBytes { inner: Some(inner), codec: Codec::Plain, .. } => Some(inner.clone()),
                _ => None,
            };
            if let Some(inner) = through {
                return write_all(rt, &Value::of(inner), bytes);
            }
            if let Kind::OutBytes { data, .. } = &mut *target.borrow_mut() {
                data.extend_from_slice(bytes);
            }
            Ok(())
        }
        1 => crate::io::write_text(rt, &obj, &String::from_utf8_lossy(bytes)),
        _ => {
            // A mod's own stream: its write(byte[], int, int) if it has one, else its write(int) byte by byte (as
            // OutputStream's own write(byte[], int, int) does).
            let class = rt.class_name(&obj);
            let has_array_write = rt.find_method(&class, "write", "([BII)V").is_some_and(|method| method.code.is_some());
            if has_array_write {
                let length = bytes.len() as i32;
                rt.invoke(Call::Virtual, "java/io/OutputStream", "write", "([BII)V", &[stream.clone(), byte_array(bytes.to_vec()), Value::I(0), Value::I(length)])?;
            } else {
                for byte in bytes {
                    rt.invoke(Call::Virtual, "java/io/OutputStream", "write", "(I)V", &[stream.clone(), Value::I(i32::from(*byte))])?;
                }
            }
            Ok(())
        }
    }
}

/// Passes collected bytes on: to the file, or (compressed, when `finishing`) to the wrapped stream.
fn pass_on(rt: &mut Rt<'_>, obj: &Obj, finishing: bool, flush_inner: bool) -> JResult<()> {
    let obj = sink(obj);
    let (codec, inner, path) = match &*obj.borrow() {
        Kind::OutBytes { codec, inner, path, .. } => (*codec, inner.clone(), path.clone()),
        _ => return Ok(()),
    };
    if codec != Codec::Plain && !finishing {
        // Compressed output waits for finish() or close().
        return Ok(());
    }
    let data = match &mut *obj.borrow_mut() {
        Kind::OutBytes { data, append, path: Some(_), .. } => {
            let taken = (std::mem::take(data), *append);
            *append = true;
            Some(taken)
        }
        Kind::OutBytes { data, inner: Some(_), .. } => Some((std::mem::take(data), true)),
        _ => None,
    };
    let Some((data, append)) = data else {
        return Ok(());
    };
    if let Some(path) = path {
        let mut file = std::fs::OpenOptions::new().create(true).write(true).append(append).truncate(!append).open(&path).map_err(|error| crate::io::io_error(rt, &path, &error))?;
        file.write_all(&data).map_err(|error| crate::io::io_error(rt, &path, &error))?;
        return Ok(());
    }
    if let Some(inner) = inner {
        let data = deflate(rt, &data, codec)?;
        let inner = Value::of(inner);
        if !data.is_empty() {
            write_all(rt, &inner, &data)?;
        }
        if flush_inner {
            rt.invoke(Call::Virtual, "java/io/OutputStream", "flush", "()V", &[inner])?;
        }
    }
    Ok(())
}

fn put(rt: &mut Rt<'_>, args: &[Value], bytes: &[u8]) -> JResult<Value> {
    write_all(rt, &args[0], bytes)?;
    Ok(Value::Void)
}

fn collected(rt: &Rt<'_>, args: &[Value]) -> JResult<Vec<u8>> {
    let obj = sink(&this(rt, args)?);
    let data = match &*obj.borrow() {
        Kind::OutBytes { data, .. } => data.clone(),
        _ => Vec::new(),
    };
    Ok(data)
}

pub fn output_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "()V" | "(I)V") => |rt, _, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/io/ByteArrayOutputStream");
            obj.replace(Kind::OutBytes { class, data: Vec::new(), path: None, append: false, inner: None, codec: Codec::Plain });
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, descriptor, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/io/OutputStream");
            let inner = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let is_stream = matches!(&*inner.borrow(), Kind::OutBytes { .. } | Kind::Instance { .. } | Kind::Writer { .. });
            let kind = if is_stream {
                let codec = match class.as_str() {
                    "java/util/zip/GZIPOutputStream" => Codec::Gzip,
                    "java/util/zip/DeflaterOutputStream" => if nowrap(args.get(2)) { Codec::Deflate } else { Codec::Zlib },
                    _ => Codec::Plain,
                };
                Kind::OutBytes { class, data: Vec::new(), path: None, append: false, inner: Some(inner), codec }
            } else {
                let path = crate::io::path_of(rt, &args[1])?;
                let append = descriptor.contains("Z)") && args.last().is_some_and(Value::z);
                Kind::OutBytes { class, data: Vec::new(), path: Some(path), append, inner: None, codec: Codec::Plain }
            };
            obj.replace(kind);
            Ok(Value::Void)
        },
        ("write", "(I)V") | ("writeByte", _) => |rt, _, args| put(rt, args, &[args[1].i() as u8]),
        ("write" | "writeBytes", "([B)V") => |rt, _, args| {
            let array = bytes_of(rt, &args[1])?;
            let bytes: Vec<u8> = match &*array.borrow() {
                Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                _ => Vec::new(),
            };
            put(rt, args, &bytes)
        },
        ("write", "([BII)V") => |rt, _, args| {
            let array = bytes_of(rt, &args[1])?;
            let bytes: Vec<u8> = match &*array.borrow() {
                Kind::Array(Array::Byte(bytes)) => {
                    let (offset, length) = (args[2].i(), args[3].i());
                    if offset < 0 || length < 0 || offset as usize + length as usize > bytes.len() {
                        return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("Range [{offset}, {offset} + {length}) out of bounds for length {}", bytes.len()))));
                    }
                    bytes[offset as usize..(offset + length) as usize].iter().map(|byte| *byte as u8).collect()
                }
                _ => Vec::new(),
            };
            put(rt, args, &bytes)
        },
        ("writeBoolean", _) => |rt, _, args| put(rt, args, &[u8::from(args[1].z())]),
        ("writeShort" | "writeChar", _) => |rt, _, args| put(rt, args, &(args[1].i() as u16).to_be_bytes()),
        ("writeInt", _) => |rt, _, args| put(rt, args, &args[1].i().to_be_bytes()),
        ("writeLong", _) => |rt, _, args| put(rt, args, &args[1].j().to_be_bytes()),
        ("writeFloat", _) => |rt, _, args| put(rt, args, &args[1].f().to_be_bytes()),
        ("writeDouble", _) => |rt, _, args| put(rt, args, &args[1].d().to_be_bytes()),
        ("writeBytes", "(Ljava/lang/String;)V") => |rt, _, args| {
            let text = crate::jdk::arg_str(args, 1).unwrap_or_default();
            let bytes: Vec<u8> = text.encode_utf16().map(|unit| unit as u8).collect();
            put(rt, args, &bytes)
        },
        ("writeChars", _) => |rt, _, args| {
            let text = crate::jdk::arg_str(args, 1).unwrap_or_default();
            let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
            put(rt, args, &bytes)
        },
        ("writeUTF", _) => |rt, _, args| {
            let text = crate::jdk::arg_str(args, 1).ok_or_else(|| rt.null_pointer())?;
            let encoded = encode_modified_utf8(&text);
            let length = u16::try_from(encoded.len()).map_err(|_| rt.throwable("java/io/UTFDataFormatException", Some(format!("encoded string ({}...) too long: {} bytes", text.chars().take(8).collect::<String>(), encoded.len()))))?;
            let mut bytes = length.to_be_bytes().to_vec();
            bytes.extend(encoded);
            put(rt, args, &bytes)
        },
        ("flush", _) => |rt, _, args| {
            let obj = this(rt, args)?;
            pass_on(rt, &obj, false, true)?;
            Ok(Value::Void)
        },
        ("finish", _) => |rt, _, args| {
            let obj = this(rt, args)?;
            pass_on(rt, &obj, true, false)?;
            Ok(Value::Void)
        },
        ("close", _) => |rt, _, args| {
            let obj = this(rt, args)?;
            pass_on(rt, &obj, true, false)?;
            // Closing a wrapper closes what it wraps.
            let inner = match &*sink(&obj).borrow() {
                Kind::OutBytes { inner, .. } => inner.clone(),
                _ => None,
            };
            if let Some(inner) = inner {
                rt.invoke(Call::Virtual, "java/io/OutputStream", "close", "()V", &[Value::of(inner)])?;
            }
            Ok(Value::Void)
        },
        ("size", _) => |rt, _, args| Ok(Value::I(collected(rt, args)?.len() as i32)),
        ("toByteArray", _) => |rt, _, args| Ok(byte_array(collected(rt, args)?)),
        ("toString", _) => |rt, _, args| Ok(string(String::from_utf8_lossy(&collected(rt, args)?).into_owned())),
        ("reset", _) => |rt, _, args| {
            let obj = sink(&this(rt, args)?);
            if let Kind::OutBytes { data, .. } = &mut *obj.borrow_mut() {
                data.clear();
            }
            Ok(Value::Void)
        },
        ("writeTo", _) => |rt, _, args| {
            let data = collected(rt, args)?;
            write_all(rt, &args[1], &data)?;
            Ok(Value::Void)
        },
        _ => return None,
    };
    let _ = owner;
    Some(native)
}

/// `Inflater` and `Deflater` objects only say which format their stream uses.
pub fn codec_object_method(owner: &str, name: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        (_, "<init>") => |rt, descriptor, args| {
            let obj = this(rt, args)?;
            let class = class_of(&obj, "java/util/zip/Inflater");
            let raw = descriptor.ends_with("Z)V") && args.last().is_some_and(Value::z);
            obj.replace(Kind::Opaque(if raw { format!("{class}:nowrap") } else { class }));
            Ok(Value::Void)
        },
        (_, "end" | "reset") => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}
