//! `java.nio` buffers over the heap: `ByteBuffer` (with its byte order and typed reads and writes), and
//! `ShortBuffer`, `IntBuffer`, `LongBuffer`, `FloatBuffer` and `DoubleBuffer`. Each holds its bytes; a typed buffer
//! made from a byte buffer (`asIntBuffer`) shares nothing, as Calcite has no direct memory: it copies the bytes left.

use crate::class::JResult;
use crate::jdk::{Native, boolean};
use crate::rt::Rt;
use crate::value::{Array, Kind, Obj, Value};

/// A buffer: element size in bytes (1 for bytes, 4 for ints...), its bytes, position and limit (in elements),
/// mark, and whether multi-byte values are big-endian.
#[derive(Clone, Debug)]
pub struct Buffer {
    pub element: u8,
    pub kind: u8,
    pub data: Vec<u8>,
    pub position: usize,
    pub limit: usize,
    pub mark: Option<usize>,
    pub big_endian: bool,
}

impl Buffer {
    fn capacity(&self) -> usize {
        self.data.len() / usize::from(self.element)
    }
}

fn kind_of(owner: &str) -> (u8, u8) {
    match owner {
        "java/nio/ShortBuffer" => (2, b'S'),
        "java/nio/CharBuffer" => (2, b'C'),
        "java/nio/IntBuffer" => (4, b'I'),
        "java/nio/LongBuffer" => (8, b'J'),
        "java/nio/FloatBuffer" => (4, b'F'),
        "java/nio/DoubleBuffer" => (8, b'D'),
        _ => (1, b'B'),
    }
}

pub fn class_name(buffer: &Buffer) -> &'static str {
    match buffer.kind {
        b'S' => "java/nio/ShortBuffer",
        b'I' => "java/nio/IntBuffer",
        b'J' => "java/nio/LongBuffer",
        b'F' => "java/nio/FloatBuffer",
        b'D' => "java/nio/DoubleBuffer",
        _ => "java/nio/ByteBuffer",
    }
}

fn new_buffer(element: u8, kind: u8, data: Vec<u8>) -> Value {
    let limit = data.len() / usize::from(element);
    Value::of(Obj::new(Kind::Buffer(Box::new(Buffer { element, kind, data, position: 0, limit, mark: None, big_endian: true }))))
}

fn with<R>(rt: &Rt<'_>, args: &[Value], body: impl FnOnce(&mut Buffer) -> R) -> JResult<R> {
    let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    let mut held = obj.borrow_mut();
    match &mut *held {
        Kind::Buffer(buffer) => Ok(body(buffer)),
        _ => Err(rt.throwable("java/lang/ClassCastException", Some("not a buffer".to_owned()))),
    }
}

/// Reads element `index` of `size` bytes.
fn read(buffer: &Buffer, index: usize, size: usize) -> Option<u64> {
    let start = index * size;
    let bytes = buffer.data.get(start..start + size)?;
    let mut value = 0u64;
    if buffer.big_endian {
        for byte in bytes {
            value = value << 8 | u64::from(*byte);
        }
    } else {
        for byte in bytes.iter().rev() {
            value = value << 8 | u64::from(*byte);
        }
    }
    Some(value)
}

fn write(buffer: &mut Buffer, index: usize, size: usize, value: u64) -> bool {
    let start = index * size;
    let big = buffer.big_endian;
    let Some(bytes) = buffer.data.get_mut(start..start + size) else { return false };
    for (offset, byte) in bytes.iter_mut().enumerate() {
        let shift = if big { (size - 1 - offset) * 8 } else { offset * 8 };
        *byte = (value >> shift) as u8;
    }
    true
}

/// The value of one element as Java sees it, from its bits.
fn to_value(kind: u8, bits: u64) -> Value {
    match kind {
        b'B' => Value::I(i32::from(bits as u8 as i8)),
        b'S' => Value::I(i32::from(bits as u16 as i16)),
        b'C' => Value::I(i32::from(bits as u16)),
        b'I' => Value::I(bits as u32 as i32),
        b'J' => Value::J(bits as i64),
        b'F' => Value::F(f32::from_bits(bits as u32)),
        _ => Value::D(f64::from_bits(bits)),
    }
}

fn to_bits(kind: u8, value: &Value) -> u64 {
    match kind {
        b'B' => u64::from(value.i() as u8),
        b'S' | b'C' => u64::from(value.i() as u16),
        b'I' => u64::from(value.i() as u32),
        b'J' => value.j() as u64,
        b'F' => u64::from(value.f().to_bits()),
        _ => value.d().to_bits(),
    }
}

/// Typed accessors on a byte buffer: `getInt`, `putFloat`... and their element kind.
fn typed(name: &str) -> Option<(u8, usize)> {
    let suffix = name.strip_prefix("get").or_else(|| name.strip_prefix("put"))?;
    Some(match suffix {
        "Short" => (b'S', 2),
        "Char" => (b'C', 2),
        "Int" => (b'I', 4),
        "Long" => (b'J', 8),
        "Float" => (b'F', 4),
        "Double" => (b'D', 8),
        _ => return None,
    })
}

fn underflow(rt: &Rt<'_>) -> crate::Thrown {
    rt.throwable("java/nio/BufferUnderflowException", None)
}

fn overflow(rt: &Rt<'_>) -> crate::Thrown {
    rt.throwable("java/nio/BufferOverflowException", None)
}

/// A get or put of one element, relative (at the position) or absolute (at an index).
fn access(rt: &Rt<'_>, name: &str, descriptor: &str, args: &[Value]) -> JResult<Value> {
    let is_get = name.starts_with("get");
    let (kind, size, element_size) = {
        let obj = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
        let held = obj.borrow();
        let Kind::Buffer(buffer) = &*held else { return Err(rt.throwable("java/lang/ClassCastException", None)) };
        match typed(name) {
            Some((kind, size)) => (kind, size, buffer.element),
            None => (buffer.kind, usize::from(buffer.element), buffer.element),
        }
    };
    // Absolute forms take an index first: get(I), getInt(I), put(IB), putInt(II)...
    let absolute = if is_get { descriptor.starts_with("(I)") } else { descriptor.starts_with("(I") && args.len() == 3 };
    with(rt, args, |buffer| {
        // A typed access on a byte buffer counts in bytes; on a typed buffer, in elements.
        let byte_offset = |index: usize| if element_size == 1 { index } else { index * size };
        let index = if absolute { args[1].i().max(0) as usize } else { buffer.position };
        let units = if element_size == 1 { size } else { 1 };
        if index + units > buffer.limit {
            return Err(if is_get { 0 } else { 1 });
        }
        let start = byte_offset(index);
        let mut bytes = [0u8; 8];
        if is_get {
            let Some(slice) = buffer.data.get(start..start + size) else { return Err(0) };
            bytes[..size].copy_from_slice(slice);
            let staged = Buffer { element: 1, kind, data: bytes[..size].to_vec(), position: 0, limit: size, mark: None, big_endian: buffer.big_endian };
            if !absolute {
                buffer.position += units;
            }
            Ok(to_value(kind, read(&staged, 0, size).unwrap_or(0)))
        } else {
            let value = if absolute { &args[2] } else { &args[1] };
            let mut staged = Buffer { element: 1, kind, data: vec![0; size], position: 0, limit: size, mark: None, big_endian: buffer.big_endian };
            write(&mut staged, 0, size, to_bits(kind, value));
            buffer.data[start..start + size].copy_from_slice(&staged.data);
            if !absolute {
                buffer.position += units;
            }
            Ok(args[0].clone())
        }
    })?
    .map_err(|kind| if kind == 0 { underflow(rt) } else { overflow(rt) })
}

fn array_bytes(rt: &Rt<'_>, value: &Value) -> JResult<(u8, Vec<u8>)> {
    let obj = value.r().ok_or_else(|| rt.null_pointer())?;
    let held = obj.borrow();
    let Kind::Array(array) = &*held else { return Err(rt.throwable("java/lang/ClassCastException", None)) };
    let mut out = Vec::new();
    let kind = match array {
        Array::Byte(items) => {
            out.extend(items.iter().map(|byte| *byte as u8));
            b'B'
        }
        Array::Short(items) => {
            out.extend(items.iter().flat_map(|item| item.to_be_bytes()));
            b'S'
        }
        Array::Char(items) => {
            out.extend(items.iter().flat_map(|item| item.to_be_bytes()));
            b'C'
        }
        Array::Int(items) => {
            out.extend(items.iter().flat_map(|item| item.to_be_bytes()));
            b'I'
        }
        Array::Long(items) => {
            out.extend(items.iter().flat_map(|item| item.to_be_bytes()));
            b'J'
        }
        Array::Float(items) => {
            out.extend(items.iter().flat_map(|item| item.to_bits().to_be_bytes()));
            b'F'
        }
        Array::Double(items) => {
            out.extend(items.iter().flat_map(|item| item.to_bits().to_be_bytes()));
            b'D'
        }
        _ => return Err(rt.throwable("java/lang/ClassCastException", None)),
    };
    Ok((kind, out))
}

pub fn method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, owner) {
        ("allocate" | "allocateDirect", "java/nio/ShortBuffer") => |rt, _, args| alloc(rt, args, "java/nio/ShortBuffer"),
        ("allocate" | "allocateDirect", "java/nio/IntBuffer") => |rt, _, args| alloc(rt, args, "java/nio/IntBuffer"),
        ("allocate" | "allocateDirect", "java/nio/LongBuffer") => |rt, _, args| alloc(rt, args, "java/nio/LongBuffer"),
        ("allocate" | "allocateDirect", "java/nio/FloatBuffer") => |rt, _, args| alloc(rt, args, "java/nio/FloatBuffer"),
        ("allocate" | "allocateDirect", "java/nio/DoubleBuffer") => |rt, _, args| alloc(rt, args, "java/nio/DoubleBuffer"),
        ("allocate" | "allocateDirect", _) => |rt, _, args| alloc(rt, args, "java/nio/ByteBuffer"),
        ("wrap", _) => |rt, _, args| {
            let (kind, data) = array_bytes(rt, &args[0])?;
            let element = match kind {
                b'S' | b'C' => 2,
                b'I' | b'F' => 4,
                b'J' | b'D' => 8,
                _ => 1,
            };
            let buffer = new_buffer(element, kind, data);
            if args.len() == 3 {
                let (offset, length) = (args[1].i().max(0) as usize, args[2].i().max(0) as usize);
                if let Some(obj) = buffer.r()
                    && let Kind::Buffer(held) = &mut *obj.borrow_mut()
                {
                    held.position = offset.min(held.limit);
                    held.limit = (offset + length).min(held.limit);
                }
            }
            Ok(buffer)
        },
        ("order", _) => |rt, descriptor, args| {
            if descriptor.starts_with("()") {
                let big = with(rt, args, |buffer| buffer.big_endian)?;
                return Ok(Value::of(Obj::new(Kind::Opaque(if big { "java/nio/ByteOrder.BIG_ENDIAN" } else { "java/nio/ByteOrder.LITTLE_ENDIAN" }.to_owned()))));
            }
            let big = match args[1].r() {
                Some(order) => !matches!(&*order.borrow(), Kind::Opaque(name) if name.ends_with("LITTLE_ENDIAN")),
                None => true,
            };
            with(rt, args, |buffer| buffer.big_endian = big)?;
            Ok(args[0].clone())
        },
        ("capacity", _) => |rt, _, args| Ok(Value::I(with(rt, args, |buffer| buffer.capacity())? as i32)),
        ("limit", _) => |rt, descriptor, args| {
            if descriptor.starts_with("()") {
                return Ok(Value::I(with(rt, args, |buffer| buffer.limit)? as i32));
            }
            let limit = args[1].i().max(0) as usize;
            with(rt, args, |buffer| {
                buffer.limit = limit.min(buffer.capacity());
                buffer.position = buffer.position.min(buffer.limit);
            })?;
            Ok(args[0].clone())
        },
        ("position", _) => |rt, descriptor, args| {
            if descriptor.starts_with("()") {
                return Ok(Value::I(with(rt, args, |buffer| buffer.position)? as i32));
            }
            let position = args[1].i().max(0) as usize;
            with(rt, args, |buffer| buffer.position = position.min(buffer.limit))?;
            Ok(args[0].clone())
        },
        ("remaining", _) => |rt, _, args| Ok(Value::I(with(rt, args, |buffer| buffer.limit.saturating_sub(buffer.position))? as i32)),
        ("hasRemaining", _) => |rt, _, args| Ok(boolean(with(rt, args, |buffer| buffer.position < buffer.limit)?)),
        ("flip", _) => |rt, _, args| {
            with(rt, args, |buffer| {
                buffer.limit = buffer.position;
                buffer.position = 0;
                buffer.mark = None;
            })?;
            Ok(args[0].clone())
        },
        ("clear", _) => |rt, _, args| {
            with(rt, args, |buffer| {
                buffer.limit = buffer.capacity();
                buffer.position = 0;
                buffer.mark = None;
            })?;
            Ok(args[0].clone())
        },
        ("rewind", _) => |rt, _, args| {
            with(rt, args, |buffer| buffer.position = 0)?;
            Ok(args[0].clone())
        },
        ("mark", _) => |rt, _, args| {
            with(rt, args, |buffer| buffer.mark = Some(buffer.position))?;
            Ok(args[0].clone())
        },
        ("reset", _) => |rt, _, args| {
            with(rt, args, |buffer| buffer.position = buffer.mark.unwrap_or(buffer.position))?;
            Ok(args[0].clone())
        },
        ("isDirect" | "isReadOnly", _) => |_, _, _| Ok(boolean(false)),
        ("hasArray", _) => |_, _, _| Ok(boolean(true)),
        ("array", _) => |rt, _, args| {
            let (kind, data) = with(rt, args, |buffer| (buffer.kind, buffer.data.clone()))?;
            let array = match kind {
                b'I' => Array::Int(data.chunks(4).map(|chunk| i32::from_be_bytes(chunk.try_into().unwrap_or([0; 4]))).collect()),
                b'J' => Array::Long(data.chunks(8).map(|chunk| i64::from_be_bytes(chunk.try_into().unwrap_or([0; 8]))).collect()),
                b'F' => Array::Float(data.chunks(4).map(|chunk| f32::from_bits(u32::from_be_bytes(chunk.try_into().unwrap_or([0; 4])))).collect()),
                b'D' => Array::Double(data.chunks(8).map(|chunk| f64::from_bits(u64::from_be_bytes(chunk.try_into().unwrap_or([0; 8])))).collect()),
                b'S' => Array::Short(data.chunks(2).map(|chunk| i16::from_be_bytes(chunk.try_into().unwrap_or([0; 2]))).collect()),
                b'C' => Array::Char(data.chunks(2).map(|chunk| u16::from_be_bytes(chunk.try_into().unwrap_or([0; 2]))).collect()),
                _ => Array::Byte(data.iter().map(|byte| *byte as i8).collect()),
            };
            Ok(Value::of(Obj::new(Kind::Array(array))))
        },
        ("arrayOffset", _) => |_, _, _| Ok(Value::I(0)),
        ("duplicate" | "slice" | "asReadOnlyBuffer", _) => |rt, descriptor, args| {
            let copy = with(rt, args, |buffer| buffer.clone())?;
            let copy = if descriptor.starts_with("()") && copy.position > 0 {
                // slice(): from the position to the limit.
                let element = usize::from(copy.element);
                let data = copy.data[copy.position * element..copy.limit * element].to_vec();
                let limit = data.len() / element;
                Buffer { data, position: 0, limit, mark: None, ..copy }
            } else {
                copy
            };
            Ok(Value::of(Obj::new(Kind::Buffer(Box::new(copy)))))
        },
        ("asShortBuffer" | "asIntBuffer" | "asLongBuffer" | "asFloatBuffer" | "asDoubleBuffer" | "asCharBuffer", _) => |rt, descriptor, args| {
            let target = descriptor.trim_start_matches("()L").trim_end_matches(';');
            let (element, kind) = kind_of(target);
            let rest = with(rt, args, |buffer| {
                let data = buffer.data[buffer.position..buffer.limit].to_vec();
                let swapped: Vec<u8> = if buffer.big_endian {
                    data
                } else {
                    // Kept big-endian inside, as every typed buffer here is.
                    data.chunks(usize::from(element)).flat_map(|chunk| chunk.iter().rev().copied().collect::<Vec<u8>>()).collect()
                };
                swapped
            })?;
            Ok(new_buffer(element, kind, rest))
        },
        ("get", _) if descriptor.contains('[') => |rt, descriptor, args| bulk(rt, false, descriptor, args),
        ("put", _) if descriptor.contains('[') => |rt, descriptor, args| bulk(rt, true, descriptor, args),
        ("put", _) if descriptor.starts_with("(Ljava/nio/") => |rt, _, args| {
            let (data, position, limit) = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Buffer(source) => (source.data.clone(), source.position * usize::from(source.element), source.limit * usize::from(source.element)),
                    _ => return Err(rt.throwable("java/lang/ClassCastException", None)),
                },
                None => return Err(rt.null_pointer()),
            };
            if let Some(source) = args[1].r()
                && let Kind::Buffer(source) = &mut *source.borrow_mut()
            {
                source.position = source.limit;
            }
            let ok = with(rt, args, |buffer| {
                let element = usize::from(buffer.element);
                let start = buffer.position * element;
                let length = limit - position;
                if start + length > buffer.limit * element {
                    return false;
                }
                buffer.data[start..start + length].copy_from_slice(&data[position..limit]);
                buffer.position += length / element;
                true
            })?;
            if !ok {
                return Err(overflow(rt));
            }
            Ok(args[0].clone())
        },
        ("get", _) => |rt, descriptor, args| access(rt, "get", descriptor, args),
        ("put", _) => |rt, descriptor, args| access(rt, "put", descriptor, args),
        ("getShort", _) => |rt, descriptor, args| access(rt, "getShort", descriptor, args),
        ("getChar", _) => |rt, descriptor, args| access(rt, "getChar", descriptor, args),
        ("getInt", _) => |rt, descriptor, args| access(rt, "getInt", descriptor, args),
        ("getLong", _) => |rt, descriptor, args| access(rt, "getLong", descriptor, args),
        ("getFloat", _) => |rt, descriptor, args| access(rt, "getFloat", descriptor, args),
        ("getDouble", _) => |rt, descriptor, args| access(rt, "getDouble", descriptor, args),
        ("putShort", _) => |rt, descriptor, args| access(rt, "putShort", descriptor, args),
        ("putChar", _) => |rt, descriptor, args| access(rt, "putChar", descriptor, args),
        ("putInt", _) => |rt, descriptor, args| access(rt, "putInt", descriptor, args),
        ("putLong", _) => |rt, descriptor, args| access(rt, "putLong", descriptor, args),
        ("putFloat", _) => |rt, descriptor, args| access(rt, "putFloat", descriptor, args),
        ("putDouble", _) => |rt, descriptor, args| access(rt, "putDouble", descriptor, args),
        ("compact", _) => |rt, _, args| {
            with(rt, args, |buffer| {
                let element = usize::from(buffer.element);
                let rest = buffer.data[buffer.position * element..buffer.limit * element].to_vec();
                buffer.data[..rest.len()].copy_from_slice(&rest);
                buffer.position = rest.len() / element;
                buffer.limit = buffer.capacity();
                buffer.mark = None;
            })?;
            Ok(args[0].clone())
        },
        _ => return None,
    };
    let _ = owner;
    Some(native)
}

fn alloc(rt: &Rt<'_>, args: &[Value], owner: &str) -> JResult<Value> {
    let count = usize::try_from(args[0].i()).map_err(|_| rt.throwable("java/lang/IllegalArgumentException", Some(format!("capacity < 0: ({} < 0)", args[0].i()))))?;
    let (element, kind) = kind_of(owner);
    Ok(new_buffer(element, kind, vec![0; count * usize::from(element)]))
}

/// Bulk `get(array[, offset, length])` and `put(array[, offset, length])`, element by element.
fn bulk(rt: &Rt<'_>, put: bool, descriptor: &str, args: &[Value]) -> JResult<Value> {
    let array_obj = args[1].r().ok_or_else(|| rt.null_pointer())?;
    let length = match &*array_obj.borrow() {
        Kind::Array(array) => array.values().len(),
        _ => 0,
    };
    let (offset, count) = if args.len() >= 4 { (args[2].i().max(0) as usize, args[3].i().max(0) as usize) } else { (0, length) };
    let _ = descriptor;
    // The relative form of one element access on this buffer.
    if put {
        let values = match &*array_obj.borrow() {
            Kind::Array(array) => array.values(),
            _ => Vec::new(),
        };
        for value in values.into_iter().skip(offset).take(count) {
            access(rt, "put", "(X)Ljava/nio/Buffer;", &[args[0].clone(), value])?;
        }
    } else {
        for index in 0..count {
            let value = access(rt, "get", "()X", &args[..1])?;
            if let Kind::Array(array) = &mut *array_obj.borrow_mut() {
                array.set(offset + index, &value);
            }
        }
    }
    Ok(args[0].clone())
}
