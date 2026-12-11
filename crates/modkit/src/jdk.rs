//! The parts of the JDK mods use most: strings, boxes, math, collections, UUIDs, optionals and exceptions.

use crate::class::JResult;
use crate::rt::{Call, Rt};
use crate::value::{Array, Boxed, CompareKey, JMap, Kind, Obj, Ref, Value};

/// The field a mod class that extends a JDK exception keeps its message in.
pub const MESSAGE_FIELD: &str = "\u{0}message";
pub const ENUM_NAME_FIELD: &str = "\u{0}name";
pub const ENUM_ORDINAL_FIELD: &str = "\u{0}ordinal";

pub type Native = fn(&mut Rt<'_>, &'static str, &[Value]) -> JResult<Value>;

const THROWABLES: &[(&str, &str)] = &[
    ("java/lang/Throwable", "java/lang/Object"),
    ("java/lang/Exception", "java/lang/Throwable"),
    ("java/lang/Error", "java/lang/Throwable"),
    ("java/lang/RuntimeException", "java/lang/Exception"),
    ("java/lang/IllegalArgumentException", "java/lang/RuntimeException"),
    ("java/lang/NumberFormatException", "java/lang/IllegalArgumentException"),
    ("java/lang/IllegalStateException", "java/lang/RuntimeException"),
    ("java/lang/NullPointerException", "java/lang/RuntimeException"),
    ("java/lang/ArithmeticException", "java/lang/RuntimeException"),
    ("java/lang/ClassCastException", "java/lang/RuntimeException"),
    ("java/lang/IndexOutOfBoundsException", "java/lang/RuntimeException"),
    ("java/lang/ArrayIndexOutOfBoundsException", "java/lang/IndexOutOfBoundsException"),
    ("java/lang/StringIndexOutOfBoundsException", "java/lang/IndexOutOfBoundsException"),
    ("java/lang/NegativeArraySizeException", "java/lang/RuntimeException"),
    ("java/lang/UnsupportedOperationException", "java/lang/RuntimeException"),
    ("java/util/NoSuchElementException", "java/lang/RuntimeException"),
    ("java/util/ConcurrentModificationException", "java/lang/RuntimeException"),
    ("java/lang/StackOverflowError", "java/lang/Error"),
    ("java/io/IOException", "java/lang/Exception"),
    ("java/io/UncheckedIOException", "java/lang/RuntimeException"),
    ("java/io/FileNotFoundException", "java/io/IOException"),
    ("java/io/EOFException", "java/io/IOException"),
    ("java/nio/file/FileSystemException", "java/io/IOException"),
    ("java/lang/ReflectiveOperationException", "java/lang/Exception"),
    ("java/util/concurrent/CompletionException", "java/lang/RuntimeException"),
    ("java/util/concurrent/ExecutionException", "java/lang/Exception"),
    ("java/net/ConnectException", "java/net/SocketException"),
    ("java/net/SocketException", "java/io/IOException"),
    ("java/lang/ClassNotFoundException", "java/lang/ReflectiveOperationException"),
    ("java/lang/NoSuchFieldException", "java/lang/ReflectiveOperationException"),
    ("java/lang/NoSuchMethodException", "java/lang/ReflectiveOperationException"),
    ("java/lang/IllegalAccessException", "java/lang/ReflectiveOperationException"),
    ("java/lang/InstantiationException", "java/lang/ReflectiveOperationException"),
    ("java/lang/reflect/InvocationTargetException", "java/lang/ReflectiveOperationException"),
    ("java/lang/annotation/IncompleteAnnotationException", "java/lang/RuntimeException"),
    ("java/lang/reflect/MalformedParameterizedTypeException", "java/lang/RuntimeException"),
    ("java/nio/file/NoSuchFileException", "java/nio/file/FileSystemException"),
    ("java/nio/file/FileAlreadyExistsException", "java/nio/file/FileSystemException"),
    ("java/nio/file/AccessDeniedException", "java/nio/file/FileSystemException"),
    ("java/nio/file/DirectoryNotEmptyException", "java/nio/file/FileSystemException"),
    ("java/nio/file/NotDirectoryException", "java/nio/file/FileSystemException"),
    ("java/util/regex/PatternSyntaxException", "java/lang/IllegalArgumentException"),
    ("java/lang/AssertionError", "java/lang/Error"),
    ("java/lang/LinkageError", "java/lang/Error"),
    ("java/lang/NoClassDefFoundError", "java/lang/LinkageError"),
    ("java/lang/ExceptionInInitializerError", "java/lang/LinkageError"),
    ("java/lang/VirtualMachineError", "java/lang/Error"),
    ("java/lang/InternalError", "java/lang/VirtualMachineError"),
    ("java/lang/OutOfMemoryError", "java/lang/VirtualMachineError"),
    ("java/lang/InterruptedException", "java/lang/Exception"),
    ("java/lang/CloneNotSupportedException", "java/lang/Exception"),
    ("java/lang/SecurityException", "java/lang/RuntimeException"),
    ("java/lang/IllegalMonitorStateException", "java/lang/RuntimeException"),
    ("java/lang/ArrayStoreException", "java/lang/RuntimeException"),
    ("java/lang/EnumConstantNotPresentException", "java/lang/RuntimeException"),
    ("java/lang/TypeNotPresentException", "java/lang/RuntimeException"),
    ("java/util/EmptyStackException", "java/lang/RuntimeException"),
    ("java/util/InputMismatchException", "java/util/NoSuchElementException"),
    ("java/util/MissingResourceException", "java/lang/RuntimeException"),
    ("java/util/IllformedLocaleException", "java/lang/RuntimeException"),
    ("java/util/concurrent/TimeoutException", "java/lang/Exception"),
    ("java/util/concurrent/CancellationException", "java/lang/IllegalStateException"),
    ("java/util/concurrent/RejectedExecutionException", "java/lang/RuntimeException"),
    ("java/io/ObjectStreamException", "java/io/IOException"),
    ("java/io/InvalidObjectException", "java/io/ObjectStreamException"),
    ("java/io/NotSerializableException", "java/io/ObjectStreamException"),
    ("java/io/UTFDataFormatException", "java/io/IOException"),
    ("java/io/UnsupportedEncodingException", "java/io/IOException"),
    ("java/io/InterruptedIOException", "java/io/IOException"),
    ("java/nio/charset/CharacterCodingException", "java/io/IOException"),
    ("java/nio/charset/MalformedInputException", "java/nio/charset/CharacterCodingException"),
    ("java/nio/file/InvalidPathException", "java/lang/IllegalArgumentException"),
    ("java/nio/file/NotLinkException", "java/nio/file/FileSystemException"),
    ("java/util/zip/ZipException", "java/io/IOException"),
    ("java/util/zip/DataFormatException", "java/lang/Exception"),
    ("java/text/ParseException", "java/lang/Exception"),
    ("java/net/MalformedURLException", "java/io/IOException"),
    ("java/net/URISyntaxException", "java/lang/Exception"),
    ("java/net/UnknownHostException", "java/io/IOException"),
    ("java/net/SocketTimeoutException", "java/io/InterruptedIOException"),
    ("java/time/DateTimeException", "java/lang/RuntimeException"),
    ("java/time/format/DateTimeParseException", "java/time/DateTimeException"),
    ("java/time/temporal/UnsupportedTemporalTypeException", "java/time/DateTimeException"),
    ("com/mojang/brigadier/exceptions/CommandSyntaxException", "java/lang/Exception"),
];

const OTHER_SUPERS: &[(&str, &[&str])] = &[
    ("java/util/AbstractMap$SimpleEntry", &["java/util/Map$Entry", "java/io/Serializable"]),
    ("java/lang/ref/WeakReference", &["java/lang/ref/Reference"]),
    ("java/lang/ref/SoftReference", &["java/lang/ref/Reference"]),
    ("java/util/concurrent/CompletableFuture$Failed", &["java/util/concurrent/CompletableFuture"]),
    ("java/util/concurrent/CompletableFuture", &["java/util/concurrent/Future", "java/util/concurrent/CompletionStage"]),
    ("java/util/AbstractMap$SimpleImmutableEntry", &["java/util/Map$Entry", "java/io/Serializable"]),
    ("java/io/StringWriter", &["java/io/Writer"]),
    ("java/io/BufferedWriter", &["java/io/Writer"]),
    ("java/io/PrintWriter", &["java/io/Writer"]),
    ("java/io/OutputStreamWriter", &["java/io/Writer"]),
    ("java/io/FileWriter", &["java/io/OutputStreamWriter"]),
    ("java/io/Writer", &["java/lang/Appendable", "java/io/Closeable", "java/io/Flushable"]),
    ("java/io/BufferedReader", &["java/io/Reader"]),
    ("java/io/StringReader", &["java/io/Reader"]),
    ("java/io/InputStreamReader", &["java/io/Reader"]),
    ("java/io/FileReader", &["java/io/InputStreamReader"]),
    ("java/io/Reader", &["java/lang/Readable", "java/io/Closeable"]),
    ("java/io/InputStream", &["java/io/Closeable"]),
    ("java/io/OutputStream", &["java/io/Closeable", "java/io/Flushable"]),
    ("java/io/FileInputStream", &["java/io/InputStream"]),
    ("java/io/ByteArrayInputStream", &["java/io/InputStream"]),
    ("java/io/FilterInputStream", &["java/io/InputStream"]),
    ("java/io/BufferedInputStream", &["java/io/FilterInputStream"]),
    ("java/io/PushbackInputStream", &["java/io/FilterInputStream"]),
    ("java/io/DataInputStream", &["java/io/FilterInputStream", "java/io/DataInput"]),
    ("java/util/zip/InflaterInputStream", &["java/io/FilterInputStream"]),
    ("java/util/zip/GZIPInputStream", &["java/util/zip/InflaterInputStream"]),
    ("java/io/FileOutputStream", &["java/io/OutputStream"]),
    ("java/io/ByteArrayOutputStream", &["java/io/OutputStream"]),
    ("java/io/FilterOutputStream", &["java/io/OutputStream"]),
    ("java/io/BufferedOutputStream", &["java/io/FilterOutputStream"]),
    ("java/io/DataOutputStream", &["java/io/FilterOutputStream", "java/io/DataOutput"]),
    ("java/util/zip/DeflaterOutputStream", &["java/io/FilterOutputStream"]),
    ("java/util/zip/GZIPOutputStream", &["java/util/zip/DeflaterOutputStream"]),
    ("java/io/Closeable", &["java/lang/AutoCloseable"]),
    ("java/nio/file/Path", &["java/lang/Comparable", "java/lang/Iterable", "java/nio/file/Watchable"]),
    ("java/lang/String", &["java/lang/CharSequence", "java/lang/Comparable"]),
    ("java/lang/StringBuilder", &["java/lang/CharSequence"]),
    ("java/lang/Integer", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/math/BigInteger", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/text/DecimalFormat", &["java/text/NumberFormat", "java/text/Format"]),
    ("java/nio/ByteBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/MappedByteBuffer", &["java/nio/ByteBuffer"]),
    ("java/nio/ShortBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/IntBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/LongBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/FloatBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/DoubleBuffer", &["java/nio/Buffer", "java/lang/Comparable"]),
    ("java/nio/CharBuffer", &["java/nio/Buffer", "java/lang/CharSequence", "java/lang/Appendable", "java/lang/Readable", "java/lang/Comparable"]),
    ("java/math/BigDecimal", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/util/HexFormat", &["java/lang/Object"]),
    ("java/util/BitSet", &["java/lang/Cloneable", "java/io/Serializable"]),
    ("java/lang/Long", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/lang/Double", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/lang/Float", &["java/lang/Number", "java/lang/Comparable"]),
    ("java/util/HashMap", &["java/util/Map", "java/util/AbstractMap"]),
    ("java/util/LinkedHashMap", &["java/util/HashMap"]),
    ("java/util/TreeMap", &["java/util/Map"]),
    ("java/util/concurrent/ConcurrentHashMap", &["java/util/Map"]),
    ("java/util/ArrayList", &["java/util/List", "java/util/AbstractList"]),
    ("java/util/LinkedList", &["java/util/List"]),
    ("java/util/List", &["java/util/Collection"]),
    ("java/util/Set", &["java/util/Collection"]),
    ("java/util/HashSet", &["java/util/Set"]),
    ("java/util/LinkedHashSet", &["java/util/HashSet"]),
    ("java/util/Collection", &["java/lang/Iterable"]),
];

pub fn supertypes(class: &str) -> &'static [&'static str] {
    for (name, parent) in THROWABLES {
        if *name == class {
            return std::slice::from_ref(parent);
        }
    }
    for (name, parents) in OTHER_SUPERS {
        if *name == class {
            return parents;
        }
    }
    &[]
}

pub fn is_throwable(class: &str) -> bool {
    THROWABLES.iter().any(|(name, _)| *name == class)
}

// ---- helpers for natives ----

pub fn arg_str(args: &[Value], index: usize) -> Option<String> {
    args.get(index).and_then(Value::r).and_then(|obj| obj.as_str())
}

pub fn string(text: impl Into<String>) -> Value {
    Value::of(Obj::string(text))
}

pub fn boolean(value: bool) -> Value {
    Value::I(i32::from(value))
}

fn receiver(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())
}

fn receiver_str(rt: &Rt<'_>, args: &[Value]) -> JResult<String> {
    let obj = receiver(rt, args)?;
    let text = match &*obj.borrow() {
        Kind::Str(text) | Kind::Builder(text) => Some(text.clone()),
        _ => None,
    };
    text.ok_or_else(|| {
        let class = rt.class_name(&obj);
        rt.throwable("java/lang/ClassCastException", Some(format!("class {} cannot be cast to class java.lang.String", class.replace('/', "."))))
    })
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn from_utf16(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

fn index_error(rt: &Rt<'_>, message: String) -> crate::rt::Thrown {
    rt.throwable("java/lang/StringIndexOutOfBoundsException", Some(message))
}

/// Java's `String.hashCode`.
pub fn string_hash(text: &str) -> i32 {
    text.encode_utf16().fold(0i32, |hash, unit| hash.wrapping_mul(31).wrapping_add(i32::from(unit)))
}

/// `toString` of objects that are not instances of the mod's classes.
pub fn text_of(rt: &mut Rt<'_>, obj: &Obj) -> String {
    // Sets and maps print in Java's iteration order.
    let unordered = matches!(&*obj.borrow(), Kind::Set(_) | Kind::MapView(..) | Kind::Map(_));
    if unordered {
        let is_map = matches!(&*obj.borrow(), Kind::Map(_));
        let snapshot = if is_map {
            crate::order::map_entries_of(rt, obj).ok().map(|entries| (entries.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>(), Some(entries.into_iter().map(|(_, value)| value).collect::<Vec<_>>())))
        } else {
            list_items(rt, &[Value::of(obj.clone())]).ok().map(|(_, items)| (items, None))
        };
        if let Some((keys, values)) = snapshot {
            return collection_text(rt, obj, keys, values);
        }
    }
    let snapshot = match &*obj.borrow() {
        Kind::Str(text) | Kind::Builder(text) => return text.clone(),
        Kind::Boxed(boxed) => return boxed_text(*boxed),
        Kind::Uuid(id) => return uuid_text(*id),
        Kind::Throwable { class, message, .. } => {
            return match message {
                Some(message) => format!("{}: {message}", class.replace('/', ".")),
                None => class.replace('/', "."),
            };
        }
        Kind::Mc(handle) => return handle.text(),
        Kind::Path(path) => return path.display().to_string(),
        Kind::Class(name) => return crate::reflect::class_text(rt, name),
        Kind::Duration(nanos) => return crate::time::duration_text(*nanos),
        Kind::Instant(nanos) => return crate::time::instant_text(*nanos),
        Kind::Local8601(nanos, kind) => return crate::time::local_kind_text(*nanos, *kind),
        Kind::Resource { path, .. } => return format!("/{path}"),
        Kind::OutBytes { class, data, .. } if class == "java/io/ByteArrayOutputStream" => return String::from_utf8_lossy(data).into_owned(),
        Kind::Pattern(pattern) => return pattern.source.clone(),
        Kind::BitSet(words) => return crate::bits::text(words),
        Kind::BigInt(value) => return value.to_string(),
        Kind::CharBuf { data, position, limit } => return String::from_utf16_lossy(&data[*position..*limit]),
        Kind::Decimal(unscaled, scale) => return crate::bignum::decimal_text(*unscaled, *scale),
        Kind::Entry { key, value, .. } => {
            let (key, value) = (key.clone(), value.clone());
            return format!("{}={}", text_of_value(rt, &key), text_of_value(rt, &value));
        }
        Kind::Writer { path: None, text, .. } => return text.clone(),
        Kind::List(items) => Some((items.clone(), None::<Vec<Value>>)),
        Kind::Set(_) | Kind::MapView(..) | Kind::Map(_) => None,
        Kind::Optional(inner) => {
            return match inner {
                Some(inner) => {
                    let inner = inner.clone();
                    format!("Optional[{}]", text_of_value(rt, &Value::of(inner)))
                }
                None => "Optional.empty".to_owned(),
            };
        }
        Kind::Atomic(value) => return format!("{}", value.i()),
        _ => None,
    };
    match snapshot {
        Some((keys, None)) => {
            let parts: Vec<String> = keys.iter().map(|item| text_of_value(rt, item)).collect();
            format!("[{}]", parts.join(", "))
        }
        Some((keys, Some(values))) => {
            let parts: Vec<String> = keys.iter().zip(&values).map(|(key, value)| format!("{}={}", text_of_value(rt, key), text_of_value(rt, value))).collect();
            format!("{{{}}}", parts.join(", "))
        }
        None => format!("{}@{:x}", rt.class_name(obj).replace('/', "."), obj.identity() & 0xFFFF_FFFF),
    }
}

/// `AbstractCollection.toString` and `AbstractMap.toString`, which print the collection itself as "(this ...)".
fn collection_text(rt: &mut Rt<'_>, obj: &Obj, keys: Vec<Value>, values: Option<Vec<Value>>) -> String {
    let mut part = |value: &Value, this: &str| -> String {
        if value.r().is_some_and(|item| item.same(obj)) { this.to_owned() } else { text_of_value(rt, value) }
    };
    match values {
        None => {
            let parts: Vec<String> = keys.iter().map(|item| part(item, "(this Collection)")).collect();
            format!("[{}]", parts.join(", "))
        }
        Some(values) => {
            let parts: Vec<String> = keys.iter().zip(&values).map(|(key, value)| format!("{}={}", part(key, "(this Map)"), part(value, "(this Map)"))).collect();
            format!("{{{}}}", parts.join(", "))
        }
    }
}

fn text_of_value(rt: &mut Rt<'_>, value: &Value) -> String {
    match value {
        Value::R(Some(obj)) => rt.to_string(obj).unwrap_or_default(),
        Value::R(None) | Value::Void => "null".to_owned(),
        Value::I(value) => value.to_string(),
        Value::J(value) => value.to_string(),
        Value::F(value) => calcite_java::float_to_string(*value),
        Value::D(value) => calcite_java::double_to_string(*value),
    }
}

fn boxed_text(boxed: Boxed) -> String {
    match boxed {
        Boxed::Int(value) => value.to_string(),
        Boxed::Long(value) => value.to_string(),
        Boxed::Float(value) => calcite_java::float_to_string(value),
        Boxed::Double(value) => calcite_java::double_to_string(value),
        Boxed::Bool(value) => value.to_string(),
        Boxed::Char(value) => char::from_u32(u32::from(value)).map(String::from).unwrap_or_default(),
        Boxed::Byte(value) => value.to_string(),
        Boxed::Short(value) => value.to_string(),
    }
}

pub fn uuid_text(id: u128) -> String {
    let hex = format!("{id:032x}");
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

pub(crate) fn parse_uuid(text: &str) -> Option<u128> {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 5 {
        return None;
    }
    let widths = [8, 4, 4, 4, 12];
    let mut id: u128 = 0;
    for (part, width) in parts.iter().zip(widths) {
        let value = u64::from_str_radix(part, 16).ok()?;
        id = (id << (width * 4)) | u128::from(value);
    }
    Some(id)
}

/// Java's `Objects.equals`, calling the mod's own `equals` where it has one.
pub fn equals(rt: &mut Rt<'_>, left: &Value, right: &Value) -> JResult<bool> {
    let (left, right) = match (left, right) {
        (Value::R(None), Value::R(None)) => return Ok(true),
        (Value::R(None), _) | (_, Value::R(None)) => return Ok(false),
        (Value::R(Some(left)), Value::R(Some(right))) => (left.clone(), right.clone()),
        (left, right) => return Ok(left.d() == right.d() && left.j() == right.j()),
    };
    if left.same(&right) {
        return Ok(true);
    }
    if let Some(same) = collection_equals(rt, &left, &right)? {
        return Ok(same);
    }
    let optionals = match (&*left.borrow(), &*right.borrow()) {
        (Kind::Optional(a), Kind::Optional(b)) => Some((a.clone(), b.clone())),
        _ => None,
    };
    if let Some((a, b)) = optionals {
        return equals(rt, &Value::R(a), &Value::R(b));
    }
    let entries = match (&*left.borrow(), &*right.borrow()) {
        (Kind::Entry { key: a, value: b, .. }, Kind::Entry { key: c, value: d, .. }) => Some((a.clone(), b.clone(), c.clone(), d.clone())),
        _ => None,
    };
    if let Some((a, b, c, d)) = entries {
        return Ok(equals(rt, &a, &c)? && equals(rt, &b, &d)?);
    }
    let is_instance = matches!(&*left.borrow(), Kind::Instance { .. });
    if is_instance {
        let result = rt.invoke(Call::Virtual, "java/lang/Object", "equals", "(Ljava/lang/Object;)Z", &[Value::of(left), Value::of(right)])?;
        return Ok(result.z());
    }
    let left = left.borrow();
    let right = right.borrow();
    Ok(match (&*left, &*right) {
        (Kind::Str(left), Kind::Str(right)) => left == right,
        (Kind::Boxed(left), Kind::Boxed(right)) => boxed_same(*left, *right),
        (Kind::Uuid(left), Kind::Uuid(right)) => left == right,
        (Kind::Class(left), Kind::Class(right)) => left == right,
        (Kind::Mc(left), Kind::Mc(right)) => left == right,
        (Kind::BitSet(left), Kind::BitSet(right)) => left == right,
        (Kind::BigInt(left), Kind::BigInt(right)) => left == right,
        (Kind::Decimal(a, b), Kind::Decimal(c, d)) => a == c && b == d,
        _ => false,
    })
}

pub fn hash_code(rt: &mut Rt<'_>, value: &Value) -> JResult<i32> {
    let Some(obj) = value.r() else {
        return Ok(0);
    };
    let is_instance = matches!(&*obj.borrow(), Kind::Instance { .. });
    if is_instance {
        return rt.invoke(Call::Virtual, "java/lang/Object", "hashCode", "()I", &[Value::of(obj)]).map(|value| value.i());
    }
    let kind = obj.borrow();
    Ok(match &*kind {
        Kind::Str(text) => string_hash(text),
        Kind::Boxed(Boxed::Int(value)) => *value,
        Kind::Boxed(Boxed::Long(value)) => (*value ^ ((*value as u64) >> 32) as i64) as i32,
        Kind::Boxed(Boxed::Bool(value)) => if *value { 1231 } else { 1237 },
        Kind::Boxed(Boxed::Char(value)) => i32::from(*value),
        Kind::Boxed(Boxed::Byte(value)) => i32::from(*value),
        Kind::Boxed(Boxed::Short(value)) => i32::from(*value),
        // Float.floatToIntBits and Double.doubleToLongBits, with NaN canonical.
        Kind::Boxed(Boxed::Float(value)) => if value.is_nan() { 0x7fc0_0000 } else { value.to_bits() as i32 },
        Kind::Boxed(Boxed::Double(value)) => {
            let bits = if value.is_nan() { 0x7ff8_0000_0000_0000 } else { value.to_bits() };
            (bits ^ (bits >> 32)) as i32
        }
        Kind::Uuid(id) => {
            let high = (*id >> 64) as i64;
            let low = *id as i64;
            let mixed = high ^ low;
            ((mixed >> 32) ^ mixed) as i32
        }
        Kind::Mc(handle) => string_hash(&handle.text()),
        Kind::BitSet(words) => crate::bits::hash(words),
        Kind::BigInt(value) => crate::bignum::int_hash(*value),
        Kind::Decimal(unscaled, scale) => crate::bignum::decimal_hash(*unscaled, *scale),
        Kind::Entry { key, value, .. } => {
            let (key, value) = (key.clone(), value.clone());
            drop(kind);
            return Ok(hash_code(rt, &key)? ^ hash_code(rt, &value)?);
        }
        Kind::Optional(inner) => {
            let inner = inner.clone();
            drop(kind);
            return hash_code(rt, &Value::R(inner));
        }
        Kind::List(_) | Kind::Set(_) | Kind::Map(_) | Kind::MapView(..) => {
            drop(kind);
            return collection_hash(rt, &obj);
        }
        _ => obj.identity() as i32,
    })
}

/// `hashCode` of JDK collections: a list's is order dependent, a set's the sum of its elements', a map's the sum of
/// each entry's `key ^ value`.
fn collection_hash(rt: &mut Rt<'_>, obj: &Obj) -> JResult<i32> {
    enum Shape {
        List(Vec<Value>),
        Set(Vec<Value>),
        Map(Vec<(Value, Value)>),
    }
    let shape = match &*obj.borrow() {
        Kind::List(items) => Shape::List(items.clone()),
        Kind::Set(items) => Shape::Set(items.clone()),
        Kind::Map(entries) => Shape::Map(entries.to_vec()),
        Kind::MapView(map, b'V') => Shape::List(view_items(map, b'V')),
        Kind::MapView(map, part) => Shape::Set(view_items(map, *part)),
        _ => Shape::List(Vec::new()),
    };
    Ok(match shape {
        Shape::List(items) => {
            let mut hash = 1i32;
            for item in &items {
                hash = hash.wrapping_mul(31).wrapping_add(hash_code(rt, item)?);
            }
            hash
        }
        Shape::Set(items) => {
            let mut hash = 0i32;
            for item in &items {
                hash = hash.wrapping_add(hash_code(rt, item)?);
            }
            hash
        }
        Shape::Map(entries) => {
            let mut hash = 0i32;
            for (key, value) in &entries {
                hash = hash.wrapping_add(hash_code(rt, key)? ^ hash_code(rt, value)?);
            }
            hash
        }
    })
}

/// `equals` of JDK collections: lists element by element, sets and maps by content whatever their order.
fn collection_equals(rt: &mut Rt<'_>, left: &Obj, right: &Obj) -> JResult<Option<bool>> {
    fn shape(obj: &Obj) -> Option<(u8, Vec<Value>, Vec<(Value, Value)>)> {
        match &*obj.borrow() {
            Kind::List(items) => Some((b'L', items.clone(), Vec::new())),
            Kind::Set(items) => Some((b'S', items.clone(), Vec::new())),
            Kind::Map(entries) => Some((b'M', Vec::new(), entries.to_vec())),
            Kind::MapView(map, b'V') => Some((b'C', view_items(map, b'V'), Vec::new())),
            Kind::MapView(map, part) => Some((b'S', view_items(map, *part), Vec::new())),
            _ => None,
        }
    }
    let (Some((left_shape, left_items, left_entries)), Some((right_shape, right_items, right_entries))) = (shape(left), shape(right)) else {
        return Ok(None);
    };
    if left_shape != right_shape || left_shape == b'C' {
        return Ok(Some(false));
    }
    match left_shape {
        b'L' => {
            if left_items.len() != right_items.len() {
                return Ok(Some(false));
            }
            for (a, b) in left_items.iter().zip(&right_items) {
                if !equals(rt, a, b)? {
                    return Ok(Some(false));
                }
            }
            Ok(Some(true))
        }
        b'S' => {
            if left_items.len() != right_items.len() {
                return Ok(Some(false));
            }
            for wanted in &left_items {
                let mut found = false;
                for item in &right_items {
                    if equals(rt, wanted, item)? {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Ok(Some(false));
                }
            }
            Ok(Some(true))
        }
        _ => {
            if left_entries.len() != right_entries.len() {
                return Ok(Some(false));
            }
            for (key, value) in &left_entries {
                match find_entry(rt, &right_entries, key)? {
                    Some(at) if equals(rt, value, &right_entries[at].1)? => {}
                    _ => return Ok(Some(false)),
                }
            }
            Ok(Some(true))
        }
    }
}

fn find_entry(rt: &mut Rt<'_>, entries: &[(Value, Value)], key: &Value) -> JResult<Option<usize>> {
    for (index, (candidate, _)) in entries.iter().enumerate() {
        if equals(rt, candidate, key)? {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

/// Whether two values of the kinds a key usually is (strings, boxed numbers, UUIDs, classes, game handles) are
/// equal, as the probe's own `equals` decides; `None` when the probe's equals is mod code.
fn plain_equals(probe: &Kind, other: &Kind) -> Option<bool> {
    Some(match (probe, other) {
        (Kind::Str(left), Kind::Str(right)) => left == right,
        (Kind::Str(_), _) => false,
        (Kind::Boxed(left), Kind::Boxed(right)) => boxed_same(*left, *right),
        (Kind::Boxed(_), _) => false,
        (Kind::Uuid(left), Kind::Uuid(right)) => left == right,
        (Kind::Uuid(_), _) => false,
        (Kind::Class(left), Kind::Class(right)) => left == right,
        (Kind::Class(_), _) => false,
        (Kind::Mc(left), Kind::Mc(right)) => left == right,
        (Kind::Mc(_), _) => false,
        _ => return None,
    })
}

/// `Integer.equals`, `Double.equals` and the rest: the same class and the same value (by bits for floating point,
/// so NaN equals NaN and 0.0 does not equal -0.0).
fn boxed_same(left: crate::value::Boxed, right: crate::value::Boxed) -> bool {
    use crate::value::Boxed;
    match (left, right) {
        (Boxed::Double(a), Boxed::Double(b)) => a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
        (Boxed::Float(a), Boxed::Float(b)) => a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
        (a, b) => a.class() == b.class() && a.value().j() == b.value().j(),
    }
}

/// Where a key is in a map, found in place when the key is a plain value (no mod code runs, nothing is copied);
/// `None` when finding it needs the key's own `equals`.
fn find_plain(obj: &Obj, key: &Value) -> Option<Option<usize>> {
    let map = obj.borrow();
    let Kind::Map(entries) = &*map else { return None };
    let probe = match key {
        Value::R(None) => return Some(entries.iter().position(|(candidate, _)| candidate.is_null())),
        Value::R(Some(probe)) => probe,
        _ => return None,
    };
    let probe_kind = probe.borrow();
    plain_equals(&probe_kind, &Kind::Map(JMap::new()))?;
    Some(entries.iter().position(|(candidate, _)| match candidate {
        Value::R(Some(candidate)) => candidate.same(probe) || plain_equals(&probe_kind, &candidate.borrow()).unwrap_or(false),
        _ => false,
    }))
}

/// Where a key is in a map.
/// Where a plain element is among items, found in place; `None` when it needs the element's own `equals`.
fn find_plain_item(items: &[Value], item: &Value) -> Option<Option<usize>> {
    let probe = match item {
        Value::R(None) => return Some(items.iter().position(Value::is_null)),
        Value::R(Some(probe)) => probe,
        _ => return None,
    };
    let probe_kind = probe.borrow();
    plain_equals(&probe_kind, &Kind::Map(JMap::new()))?;
    Some(items.iter().position(|candidate| match candidate {
        Value::R(Some(candidate)) => candidate.same(probe) || plain_equals(&probe_kind, &candidate.borrow()).unwrap_or(false),
        _ => false,
    }))
}

/// How many elements a collection has, counted in place where it can be.
fn collection_len(rt: &mut Rt<'_>, args: &[Value]) -> JResult<usize> {
    if let Some(obj) = args.first().and_then(Value::r) {
        match &*obj.borrow() {
            Kind::List(items) | Kind::Set(items) | Kind::Stream(items) => return Ok(items.len()),
            Kind::Map(entries) => return Ok(entries.len()),
            _ => {}
        }
    }
    Ok(list_items(rt, args)?.1.len())
}

/// Maps at least this large are looked up through their hash index.
const INDEXED_FROM: usize = 8;

/// Builds a map's hash index if it has none (each key's Java hash code).
fn ensure_index(rt: &mut Rt<'_>, obj: &Obj) -> JResult<bool> {
    let keys: Vec<Value> = match &*obj.borrow() {
        Kind::Map(entries) if entries.index().is_some() => return Ok(true),
        Kind::Map(entries) if entries.len() >= INDEXED_FROM => entries.iter().map(|(key, _)| key.clone()).collect(),
        _ => return Ok(false),
    };
    let mut hashes = Vec::with_capacity(keys.len());
    for key in &keys {
        hashes.push(hash_code(rt, key)?);
    }
    if let Kind::Map(entries) = &mut *obj.borrow_mut()
        && entries.len() == hashes.len()
    {
        entries.set_index(&hashes);
        return Ok(true);
    }
    Ok(false)
}

/// Where a key is in a map, through the hash index: the candidates with the key's hash, then `equals`.
fn find_indexed(rt: &mut Rt<'_>, obj: &Obj, key: &Value, hash: i32) -> JResult<Option<usize>> {
    let candidates: Vec<(usize, Value)> = match &*obj.borrow() {
        Kind::Map(entries) => match entries.index() {
            Some(index) => index.get(&hash).map(|ats| ats.iter().filter_map(|at| entries.get(*at as usize).map(|(candidate, _)| (*at as usize, candidate.clone()))).collect()).unwrap_or_default(),
            None => return Ok(None),
        },
        _ => return Ok(None),
    };
    for (at, candidate) in candidates {
        if candidate.r().zip(key.r()).is_some_and(|(left, right)| left.same(&right)) || equals(rt, key, &candidate)? {
            return Ok(Some(at));
        }
    }
    Ok(None)
}

/// Where a key is in a map.
fn find_key(rt: &mut Rt<'_>, obj: &Obj, key: &Value) -> JResult<Option<usize>> {
    if crate::order::is_identity(rt, obj) {
        return Ok(match &*obj.borrow() {
            Kind::Map(entries) => entries.iter().position(|(candidate, _)| identical(candidate, key)),
            _ => None,
        });
    }
    if ensure_index(rt, obj)? {
        let hash = hash_code(rt, key)?;
        return find_indexed(rt, obj, key, hash);
    }
    if let Some(found) = find_plain(obj, key) {
        return Ok(found);
    }
    let entries = match &*obj.borrow() {
        Kind::Map(entries) => entries.clone(),
        _ => return Err(rt.unsupported("this kind of map")),
    };
    find_entry(rt, &entries, key)
}

/// Java's `==` on two values: the same object, or equal primitives.
fn identical(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::R(Some(left)), Value::R(Some(right))) => left.same(right),
        (Value::R(None) | Value::Void, Value::R(None) | Value::Void) => true,
        (Value::I(left), Value::I(right)) => left == right,
        (Value::J(left), Value::J(right)) => left == right,
        _ => false,
    }
}

fn map_value_at(obj: &Obj, at: Option<usize>) -> Option<Value> {
    match (&*obj.borrow(), at) {
        (Kind::Map(entries), Some(at)) => entries.get(at).map(|(_, value)| value.clone()),
        _ => None,
    }
}

fn map_entries(rt: &Rt<'_>, args: &[Value]) -> JResult<(Obj, Vec<(Value, Value)>)> {
    let obj = receiver(rt, args)?;
    let entries = match &*obj.borrow() {
        Kind::Map(entries) => entries.to_vec(),
        _ => return Err(rt.unsupported("this kind of map")),
    };
    Ok((obj, entries))
}

/// A collection's elements in Java's iteration order.
pub fn collection_items(rt: &mut Rt<'_>, obj: &Obj) -> JResult<Vec<Value>> {
    Ok(list_items(rt, &[Value::of(obj.clone())])?.1)
}

fn list_items(rt: &mut Rt<'_>, args: &[Value]) -> JResult<(Obj, Vec<Value>)> {
    let obj = receiver(rt, args)?;
    let items = match &*obj.borrow() {
        Kind::List(items) | Kind::Set(items) | Kind::Stream(items) => Some(items.clone()),
        Kind::Map(entries) => Some(entries.iter().map(|(key, _)| key.clone()).collect()),
        Kind::Array(array) => Some(array.values()),
        Kind::Iter { items, at, .. } => Some(items[(*at).min(items.len())..].to_vec()),
        Kind::MapView(..) => None,
        _ => None,
    };
    let view = match &*obj.borrow() {
        Kind::MapView(map, part) => Some((map.clone(), *part)),
        _ => None,
    };
    if let Some((map, part)) = view {
        return Ok((obj, crate::order::view_items(rt, &map, part)?));
    }
    let is_set = matches!(&*obj.borrow(), Kind::Set(_));
    let items = match items {
        Some(items) if is_set => crate::order::items(rt, &obj, items)?,
        Some(items) => items,
        // A mod's own collection class: read it through its iterator.
        None => crate::inherit::elements(rt, &args[0])?,
    };
    Ok((obj, items))
}

fn set_items(obj: &Obj, items: Vec<Value>) {
    let view = match &*obj.borrow() {
        Kind::MapView(map, part) => Some((map.clone(), *part)),
        _ => None,
    };
    if let Some((map, part)) = view {
        // What a removal through the view left: the map keeps the entries still in it.
        let current = view_items(&map, part);
        let mut kept = Vec::new();
        let mut remaining = items;
        for (index, item) in current.iter().enumerate() {
            if let Some(at) = remaining.iter().position(|left| same(left, item)) {
                remaining.remove(at);
                kept.push(index);
            }
        }
        if let Kind::Map(entries) = &mut *map.borrow_mut() {
            let mut index = 0;
            entries.retain(|_| {
                index += 1;
                kept.contains(&(index - 1))
            });
        }
        return;
    }
    let mut kind = obj.borrow_mut();
    match &mut *kind {
        Kind::List(existing) | Kind::Set(existing) => *existing = items,
        _ => {}
    }
}

/// The elements of a map view, in the map's order: keys, values, or entries.
pub(crate) fn view_items(map: &Obj, part: u8) -> Vec<Value> {
    match &*map.borrow() {
        Kind::Map(entries) => entries
            .iter()
            .map(|(key, value)| match part {
                b'K' => key.clone(),
                b'V' => value.clone(),
                _ => Value::of(Obj::new(Kind::Entry { key: key.clone(), value: value.clone(), map: Some(map.clone()) })),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The same element, as a view and its map hand it out (the same object, or an equal primitive). Entries are fresh
/// objects each time, so they compare by their key.
fn same(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::R(Some(left)), Value::R(Some(right))) => {
            if left.same(right) {
                return true;
            }
            match (&*left.borrow(), &*right.borrow()) {
                (Kind::Entry { key: left, .. }, Kind::Entry { key: right, .. }) => same(left, right),
                (Kind::Str(left), Kind::Str(right)) => left == right,
                (Kind::Boxed(left), Kind::Boxed(right)) => format!("{left:?}") == format!("{right:?}"),
                _ => false,
            }
        }
        (Value::R(None), Value::R(None)) => true,
        (Value::I(left), Value::I(right)) => left == right,
        (Value::J(left), Value::J(right)) => left == right,
        _ => false,
    }
}

/// Removes the element at an index of a collection (or of the map behind a view).
fn remove_at(obj: &Obj, index: usize) {
    let map = match &*obj.borrow() {
        Kind::MapView(map, _) => Some(map.clone()),
        _ => None,
    };
    let target = map.unwrap_or_else(|| obj.clone());
    match &mut *target.borrow_mut() {
        Kind::List(items) | Kind::Set(items) if index < items.len() => {
            items.remove(index);
        }
        Kind::Map(entries) if index < entries.len() => {
            entries.remove(index);
        }
        _ => {}
    }
}

fn check_index(rt: &Rt<'_>, index: i32, length: usize) -> JResult<usize> {
    usize::try_from(index)
        .ok()
        .filter(|index| *index < length)
        .ok_or_else(|| rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("Index {index} out of bounds for length {length}"))))
}

pub fn new_list(items: Vec<Value>) -> Value {
    Value::of(Obj::new(Kind::List(items)))
}

fn parse_int(rt: &Rt<'_>, text: Option<String>, radix: u32) -> JResult<i32> {
    let Some(text) = text else {
        return Err(rt.throwable("java/lang/NumberFormatException", Some("Cannot parse null string: null".to_owned())));
    };
    i32::from_str_radix(&text, radix).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))))
}

fn format_java(rt: &mut Rt<'_>, pattern: &str, values: &[Value]) -> JResult<String> {
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    let mut next = 0;
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = String::new();
        while let Some(&peek) = chars.peek() {
            spec.push(peek);
            chars.next();
            if peek.is_ascii_alphabetic() || peek == '%' {
                break;
            }
        }
        let conversion = spec.chars().last().unwrap_or('s');
        let value = values.get(next).cloned().unwrap_or_else(Value::null);
        match conversion {
            '%' => out.push('%'),
            'n' => out.push('\n'),
            'd' => {
                out.push_str(&value.j().to_string());
                next += 1;
            }
            'f' => {
                let precision = spec.split('.').nth(1).and_then(|digits| digits.trim_end_matches('f').parse().ok()).unwrap_or(6);
                out.push_str(&format!("{:.*}", precision, value.d()));
                next += 1;
            }
            _ => {
                out.push_str(&text_of_value(rt, &value));
                next += 1;
            }
        }
    }
    Ok(out)
}

fn varargs(args: &[Value], index: usize) -> Vec<Value> {
    match args.get(index).and_then(Value::r) {
        Some(obj) => match &*obj.borrow() {
            Kind::Array(array) => array.values(),
            _ => vec![Value::of(obj.clone())],
        },
        None => Vec::new(),
    }
}

/// Finds the Rust version of a JDK method, if Calcite has one.
#[allow(clippy::too_many_lines)]
pub fn lookup(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    if let Some(native) = crate::reflect::method(owner, name, descriptor) {
        return Some(native);
    }
    if owner.starts_with("java/lang/invoke/") && let Some(native) = crate::handles::method(owner, name, descriptor) {
        return Some(native);
    }
    if owner.starts_with("java/time/") || owner == "java/util/Date" {
        return crate::time::method(owner, name, descriptor);
    }
    if let Some(native) = jdk_enum_method(owner, name) {
        return Some(native);
    }
    if owner == "java/nio/charset/Charset" {
        return charset_method(name);
    }
    if matches!(
        owner,
        "java/util/concurrent/TimeUnit" | "java/util/concurrent/Executors" | "java/util/concurrent/Executor" | "java/util/concurrent/ExecutorService" | "java/util/concurrent/ScheduledExecutorService" | "java/util/concurrent/ThreadPoolExecutor" | "java/util/concurrent/ScheduledThreadPoolExecutor" | "java/util/concurrent/ForkJoinPool" | "java/util/concurrent/AbstractExecutorService"
    ) {
        return crate::executor::method(owner, name, descriptor);
    }
    let native: Native = match (owner, name) {
        ("java/lang/Object", "<init>") => |_, _, _| Ok(Value::Void),
        ("java/lang/Object", "toString") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(string(text_of(rt, &obj)))
        },
        ("java/lang/Object", "equals") => |rt, _, args| {
            let left = receiver(rt, args)?;
            let is_instance = matches!(&*left.borrow(), Kind::Instance { .. });
            if is_instance {
                return Ok(boolean(args.get(1).and_then(Value::r).is_some_and(|right| right.same(&left))));
            }
            equals(rt, &args[0], &args[1]).map(boolean)
        },
        ("java/lang/Object", "hashCode") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let is_instance = matches!(&*obj.borrow(), Kind::Instance { .. });
            if is_instance {
                return Ok(Value::I(obj.identity() as i32));
            }
            hash_code(rt, &args[0]).map(Value::I)
        },
        ("java/lang/Object", "getClass") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(Value::of(Obj::class(&rt.class_name(&obj))))
        },

        ("java/lang/Enum", "<init>") => |rt, _, args| {
            let target = args.first().and_then(Value::r);
            rt.put_field("java/lang/Enum", ENUM_NAME_FIELD, &target, args[1].clone())?;
            rt.put_field("java/lang/Enum", ENUM_ORDINAL_FIELD, &target, args[2].clone())?;
            Ok(Value::Void)
        },
        ("java/lang/Enum", "name" | "toString") => |rt, _, args| rt.get_field("java/lang/Enum", ENUM_NAME_FIELD, "Ljava/lang/String;", &args[0].r()),
        ("java/lang/Enum", "ordinal") => |rt, _, args| rt.get_field("java/lang/Enum", ENUM_ORDINAL_FIELD, "I", &args[0].r()),
        ("java/lang/Enum", "compareTo") => |rt, _, args| {
            let left = rt.get_field("java/lang/Enum", ENUM_ORDINAL_FIELD, "I", &args[0].r())?.i();
            let right = rt.get_field("java/lang/Enum", ENUM_ORDINAL_FIELD, "I", &args[1].r())?.i();
            Ok(Value::I(left - right))
        },
        ("java/lang/Enum", "hashCode") => |rt, _, args| Ok(Value::I(receiver(rt, args)?.identity() as i32)),
        ("java/lang/Enum", "equals") => |rt, _, args| Ok(boolean(args[1].r().is_some_and(|other| other.same(&receiver(rt, args).expect("receiver checked"))))),
        ("java/lang/Enum", "getDeclaringClass") => |rt, _, args| {
            // The enum class itself, also for a constant with a body (an anonymous subclass).
            let obj = receiver(rt, args)?;
            let mut class = rt.class_name(&obj);
            while let Some(info) = rt.state.class(&class) {
                if info.super_name == "java/lang/Enum" {
                    break;
                }
                class = info.super_name.to_owned();
            }
            Ok(crate::reflect::class_value(&class))
        },
        ("java/lang/Object", "clone") => |rt, _, args| {
            // Object.clone, called from a Cloneable class's own clone(): a shallow copy of its fields.
            let obj = receiver(rt, args)?;
            let copy = match &*obj.borrow() {
                Kind::Instance { class, fields } => Kind::Instance { class, fields: fields.clone() },
                Kind::Array(array) => Kind::Array(array.duplicate()),
                _ => return Err(rt.throwable("java/lang/CloneNotSupportedException", Some(rt.class_name(&obj).replace('/', ".")))),
            };
            Ok(Value::of(Obj::new(copy)))
        },
        (array, "clone") if array.starts_with('[') => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let copy = match &*obj.borrow() {
                Kind::Array(array) => array.duplicate(),
                _ => return Err(rt.unsupported("clone of a non-array")),
            };
            Ok(Value::of(Obj::new(Kind::Array(copy))))
        },
        ("java/lang/Enum", "valueOf") => |rt, _, args| {
            let class = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(name) => name.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            let wanted = arg_str(args, 1).ok_or_else(|| rt.throwable("java/lang/NullPointerException", Some("Name is null".to_owned())))?;
            let found = rt.state.class(&class).and_then(|info| info.fields.iter().find(|field| field.is_static && field.meta.access & 0x4000 != 0 && field.name == wanted).map(|field| (info.name, field.name, field.descriptor)));
            match found {
                Some((owner, field, descriptor)) => rt.get_static(owner, field, descriptor),
                None if jdk_enum_constants(&class).is_some_and(|names| names.contains(&wanted.as_str())) => {
                    let class = crate::mc::leak(class);
                    rt.get_static(class, crate::mc::leak(wanted), &format!("L{class};"))
                }
                None => Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("No enum constant {}.{wanted}", class.replace('/', "."))))),
            }
        },
        ("java/lang/Record", "<init>") => |_, _, _| Ok(Value::Void),

        // Brigadier's syntax exception: built by the converted exception types from a `Message` and, when parsing,
        // the input and cursor, which the message then points at as vanilla does.
        ("com/mojang/brigadier/exceptions/CommandSyntaxException", "<init>") if descriptor.starts_with("(Lcom/mojang/brigadier/exceptions/CommandExceptionType;") => |rt, descriptor, args| {
            let target = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            let mut message = match args.get(2) {
                Some(raw) if raw.r().is_some() => {
                    let text = rt.invoke(Call::Interface, "com/mojang/brigadier/Message", "getString", "()Ljava/lang/String;", std::slice::from_ref(raw))?;
                    text.r().map(|text| text_of(rt, &text)).unwrap_or_default()
                }
                _ => String::new(),
            };
            if descriptor.contains("Ljava/lang/String;I)") {
                let input = arg_str(args, 3);
                let cursor = args[4].i();
                if let Some(input) = input.filter(|_| cursor >= 0) {
                    let units: Vec<u16> = input.encode_utf16().collect();
                    let cursor = (cursor as usize).min(units.len());
                    let mut context = String::new();
                    if cursor > 10 {
                        context.push_str("...");
                    }
                    context.push_str(&String::from_utf16_lossy(&units[cursor.saturating_sub(10)..cursor]));
                    context.push_str("<--[HERE]");
                    message = format!("{message} at position {cursor}: {context}");
                }
            }
            let uninit = matches!(&*target.borrow(), Kind::Uninit(_));
            if uninit {
                target.replace(Kind::Throwable { class: "com/mojang/brigadier/exceptions/CommandSyntaxException".to_owned(), message: Some(message), cause: None });
            } else {
                rt.put_field("java/lang/Throwable", MESSAGE_FIELD, &Some(target), string(&message))?;
            }
            Ok(Value::Void)
        },
        ("com/mojang/brigadier/exceptions/CommandSyntaxException", "getRawMessage") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(crate::text::component(crate::host::Text::literal(rt.message_of(&obj).unwrap_or_default())))
        },
        // Exceptions: JDK ones become Throwable objects; mod subclasses keep their message in a field.
        (class, "<init>") if is_throwable(class) => |rt, descriptor, args| {
            let target = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
            let message = if descriptor.starts_with("(Ljava/lang/String;") { arg_str(args, 1) } else { None };
            let cause = if descriptor.contains("Ljava/lang/Throwable;") { args.last().and_then(Value::r) } else { None };
            // `Throwable(cause)`: the message is the cause's toString.
            let message = match (message, &cause) {
                (Some(message), _) => Some(message),
                (None, Some(cause)) => Some(rt.to_string(cause)?),
                (None, None) => None,
            };
            let uninit = match &*target.borrow() {
                Kind::Uninit(class) => Some(class.clone()),
                _ => None,
            };
            match uninit {
                Some(class) => target.replace(Kind::Throwable { class, message, cause }),
                None => rt.put_field("java/lang/Throwable", MESSAGE_FIELD, &Some(target), message.map_or_else(Value::null, string))?,
            }
            Ok(Value::Void)
        },
        (class, "getMessage" | "getLocalizedMessage") if is_throwable(class) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(rt.message_of(&obj).map_or_else(Value::null, string))
        },
        (class, "printStackTrace") if is_throwable(class) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let text = rt.describe(&crate::rt::Thrown(obj));
            rt.host.log(crate::host::LogLevel::Error, "mod", &text);
            Ok(Value::Void)
        },
        (class, "getCause") if is_throwable(class) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let cause = match &*obj.borrow() {
                Kind::Throwable { cause, .. } => cause.clone(),
                _ => None,
            };
            Ok(Value::R(cause))
        },
        (class, "toString") if is_throwable(class) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(string(rt.describe(&crate::rt::Thrown(obj))))
        },

        ("java/lang/String", _) => return string_method(name, descriptor),
        ("java/lang/CharSequence", "length" | "charAt" | "toString" | "isEmpty" | "subSequence" | "chars") => return string_method(name, descriptor).or_else(|| builder_method(name, descriptor)),
        // A builder reads like the string it holds.
        ("java/lang/StringBuilder" | "java/lang/StringBuffer", _) => {
            return builder_method(name, descriptor).or_else(|| {
                matches!(name, "charAt" | "codePointAt" | "codePointBefore" | "codePointCount" | "indexOf" | "lastIndexOf" | "substring" | "subSequence" | "chars" | "codePoints" | "getChars" | "offsetByCodePoints" | "compareTo").then(|| string_method(name, descriptor)).flatten()
            });
        }
        ("java/lang/Integer" | "java/lang/Long" | "java/lang/Double" | "java/lang/Float" | "java/lang/Boolean" | "java/lang/Character" | "java/lang/Number" | "java/lang/Short" | "java/lang/Byte", _) => return number_method(owner, name, descriptor),
        ("java/lang/Math" | "java/lang/StrictMath", _) => return math_method(name, descriptor),
        ("java/lang/System", "currentTimeMillis") => |_, _, _| Ok(Value::J(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64))),
        ("java/lang/System", "nanoTime") => |_, _, _| Ok(Value::J(std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_nanos() as i64))),
        ("java/lang/System", "getProperty") => |_, _, args| {
            let key = arg_str(args, 0).unwrap_or_default();
            Ok(system_property(&key).map_or_else(|| args.get(1).cloned().unwrap_or_else(Value::null), string))
        },
        ("java/lang/System", "getenv") => |_, _, args| match args.first() {
            Some(_) => Ok(arg_str(args, 0).and_then(|key| std::env::var(key).ok()).map_or_else(Value::null, string)),
            None => Ok(Value::of(Obj::new(Kind::Map(std::env::vars().map(|(key, value)| (string(key), string(value))).collect::<Vec<_>>().into())))),
        },
        ("java/lang/System", "identityHashCode") => |_, _, args| Ok(Value::I(args[0].r().map_or(0, |obj| obj.identity() as i32))),
        ("java/lang/System", "lineSeparator") => |_, _, _| Ok(string("\n")),
        ("java/lang/System", "arraycopy") => |rt, _, args| {
            let (source, from, target, to, length) = (args[0].r(), args[1].i(), args[2].r(), args[3].i(), args[4].i());
            for offset in 0..length.max(0) {
                let value = rt.array_load(&source, from + offset)?;
                rt.array_store(&target, to + offset, value)?;
            }
            Ok(Value::Void)
        },
        ("java/util/Objects", _) => return objects_method(name, descriptor),
        ("java/io/PrintStream", "println" | "print") => |rt, descriptor, args| {
            let text = match crate::descriptor::parameters(descriptor).first() {
                Some(parameter) => rt.stringify(parameter.as_bytes()[0], &args[1])?,
                None => String::new(),
            };
            rt.host.log(crate::host::LogLevel::Info, "STDOUT", &text);
            Ok(Value::Void)
        },
        ("java/io/PrintStream", "printf" | "format") => |rt, _, args| {
            let pattern = arg_str(args, 1).unwrap_or_default();
            let values = varargs(args, 2);
            let text = format_java(rt, &pattern, &values)?;
            rt.host.log(crate::host::LogLevel::Info, "STDOUT", text.trim_end_matches('\n'));
            Ok(args[0].clone())
        },
        ("java/io/PrintStream", "flush") => |_, _, _| Ok(Value::Void),
        ("java/util/Comparator", _) => return comparator_method(name, descriptor),
        ("java/util/regex/Pattern", _) => return crate::regex::pattern_method(name, descriptor),
        ("java/util/ServiceLoader", "load" | "loadInstalled") => |rt, _, args| {
            let interface = match args.first().and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(name) => name.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            Ok(new_list(service_providers(rt, &interface)?))
        },
        ("java/util/ServiceLoader", "findFirst") => |rt, _, args| {
            let first = list_items(rt, args)?.1.into_iter().next();
            Ok(Value::of(Obj::new(Kind::Optional(first.and_then(|value| value.r())))))
        },
        ("java/util/ServiceLoader", "iterator") => |rt, _, args| Ok(Value::of(Obj::new(Kind::Iter { items: list_items(rt, args)?.1, at: 0, source: None, removed: 0 }))),
        ("java/util/ServiceLoader", "stream") => |rt, _, args| {
            // Providers: `get()` gives the instance.
            let providers = list_items(rt, args)?.1.into_iter().map(|instance| Value::of(Obj::new(Kind::Composite(crate::value::Composite::Constant(instance))))).collect();
            Ok(Value::of(Obj::new(Kind::Stream(providers))))
        },
        ("java/util/ServiceLoader", "reload") => |_, _, _| Ok(Value::Void),
        ("java/util/concurrent/ConcurrentHashMap", "newKeySet") => |_, _, _| Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
        ("java/util/concurrent/ConcurrentHashMap$KeySetView", _) => return collection_method("java/util/Set", name, descriptor),
        ("java/util/regex/Matcher" | "java/util/regex/MatchResult", _) => return crate::regex::matcher_method(name, descriptor),
        ("java/lang/Class", "getResource" | "getResourceAsStream") => |rt, descriptor, args| {
            let name = arg_str(args, 1).unwrap_or_default();
            let class = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(class) => class.clone(),
                    _ => String::new(),
                },
                None => String::new(),
            };
            // Relative names are looked up in the class's package.
            let path = match name.strip_prefix('/') {
                Some(absolute) => absolute.to_owned(),
                None => match class.rsplit_once('/') {
                    Some((package, _)) => format!("{package}/{name}"),
                    None => name,
                },
            };
            resource_lookup(rt, &path, descriptor.ends_with("InputStream;"))
        },
        ("java/lang/ClassLoader", "getResource" | "getResourceAsStream" | "getSystemResource" | "getSystemResourceAsStream") => |rt, descriptor, args| {
            let name = args.iter().rev().find_map(|arg| arg.r().and_then(|obj| obj.as_str())).unwrap_or_default();
            resource_lookup(rt, &name, descriptor.ends_with("InputStream;"))
        },
        ("java/lang/ClassLoader", "getResources" | "getSystemResources") => |rt, _, args| {
            let name = args.iter().rev().find_map(|arg| arg.r().and_then(|obj| obj.as_str())).unwrap_or_default();
            let found: Vec<Value> = crate::io::find_resource(rt, &name).into_iter().collect();
            Ok(Value::of(Obj::new(Kind::Iter { items: found, at: 0, source: None, removed: 0 })))
        },
        ("java/lang/Class", "getClassLoader") | ("java/lang/Thread", "getContextClassLoader") | ("java/lang/ClassLoader", "getSystemClassLoader" | "getPlatformClassLoader") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/ClassLoader".to_owned())))),
        ("java/net/URL", _) => return crate::io::path_method("java/net/URL", name),
        ("java/nio/file/Path" | "java/nio/file/Paths" | "java/io/File" | "sun/nio/fs/UnixPath", _) => return crate::io::path_method(owner, name),
        ("java/nio/file/Files", _) => return crate::io::files_method(name, descriptor),
        ("java/nio/file/attribute/BasicFileAttributes", _) => return crate::io::attributes_method(name),
        ("java/nio/file/attribute/FileTime", "toMillis") => return crate::time::method("java/time/Instant", "toEpochMilli", descriptor),
        ("java/nio/file/attribute/FileTime", "toInstant") => |_, _, args| Ok(args[0].clone()),
        ("java/nio/file/attribute/FileTime", "fromMillis") => return crate::time::method("java/time/Instant", "ofEpochMilli", descriptor),
        ("java/nio/file/attribute/FileTime", "compareTo" | "equals" | "hashCode" | "toString") => return crate::time::method("java/time/Instant", name, descriptor),
        ("java/io/Reader" | "java/io/BufferedReader" | "java/io/StringReader" | "java/io/InputStreamReader" | "java/io/FileReader" | "java/io/FilterReader" | "java/io/PushbackReader" | "java/io/LineNumberReader", _) => return crate::io::reader_method(name, descriptor),
        ("java/io/InputStream" | "java/io/FileInputStream" | "java/io/BufferedInputStream" | "java/io/ByteArrayInputStream" | "java/io/FilterInputStream" | "java/io/DataInputStream" | "java/io/DataInput" | "java/io/PushbackInputStream" | "java/util/zip/GZIPInputStream" | "java/util/zip/InflaterInputStream", _) => return crate::bytes::input_method(owner, name, descriptor),
        ("java/io/OutputStream" | "java/io/FileOutputStream" | "java/io/BufferedOutputStream" | "java/io/ByteArrayOutputStream" | "java/io/FilterOutputStream" | "java/io/DataOutputStream" | "java/io/DataOutput" | "java/util/zip/GZIPOutputStream" | "java/util/zip/DeflaterOutputStream", _) => return crate::bytes::output_method(owner, name, descriptor),
        ("java/util/zip/Inflater" | "java/util/zip/Deflater", _) => return crate::bytes::codec_object_method(owner, name),
        ("java/io/Writer" | "java/io/FilterWriter" | "java/io/BufferedWriter" | "java/io/FileWriter" | "java/io/StringWriter" | "java/io/PrintWriter" | "java/io/OutputStreamWriter", _) => return crate::io::writer_method(owner, name, descriptor),
        ("java/util/function/Predicate" | "java/util/function/BiPredicate" | "java/util/function/IntPredicate" | "java/util/function/LongPredicate" | "java/util/function/DoublePredicate" | "java/util/function/Function" | "java/util/function/BiFunction" | "java/util/function/UnaryOperator" | "java/util/function/Consumer" | "java/util/function/BiConsumer" | "java/util/function/Supplier" | "java/util/function/IntFunction" | "java/util/function/ToIntFunction" | "java/util/function/BooleanSupplier" | "java/util/function/IntUnaryOperator" | "java/lang/Runnable", _) => return function_method(name),
        ("java/util/UUID", _) => return uuid_method(name),
        ("java/util/Optional" | "java/util/OptionalInt" | "java/util/OptionalLong" | "java/util/OptionalDouble", "stream") => |_, _, args| {
            let inner = args[0].r().and_then(|obj| match &*obj.borrow() {
                Kind::Optional(inner) => inner.clone(),
                _ => None,
            });
            Ok(Value::of(Obj::new(Kind::Stream(inner.into_iter().map(Value::of).collect()))))
        },
        ("java/util/Optional" | "java/util/OptionalInt" | "java/util/OptionalLong" | "java/util/OptionalDouble", _) => return optional_method(name),
        ("java/util/Random" | "java/util/concurrent/ThreadLocalRandom" | "java/util/random/RandomGenerator", _) => return random_method(name, descriptor),
        ("java/util/concurrent/atomic/AtomicInteger" | "java/util/concurrent/atomic/AtomicLong" | "java/util/concurrent/atomic/AtomicBoolean" | "java/util/concurrent/atomic/AtomicReference", _) => return crate::streams::atomic_method(name),
        ("java/util/concurrent/Semaphore" | "java/util/concurrent/CountDownLatch", _) => return counter_method(owner, name),
        ("java/util/stream/Stream$Builder" | "java/util/stream/IntStream$Builder" | "java/util/stream/LongStream$Builder" | "java/util/stream/DoubleStream$Builder", _) => return crate::streams::builder_method(name),
        ("java/util/stream/Stream" | "java/util/stream/IntStream" | "java/util/stream/LongStream" | "java/util/stream/DoubleStream" | "java/util/stream/BaseStream", _) => return crate::streams::stream_method(owner, name, descriptor),
        ("java/util/stream/Collectors", _) => return crate::streams::collectors_method(name, descriptor),
        ("java/util/stream/Collector", _) => return crate::streams::collector_method(name),
        ("java/util/concurrent/CompletableFuture" | "java/util/concurrent/CompletionStage" | "java/util/concurrent/Future", _) => return crate::streams::future_method(name),
        ("java/util/concurrent/CompletableFuture$Failed", _) => return crate::streams::failed_method(name),
        ("java/util/concurrent/locks/Lock" | "java/util/concurrent/locks/ReentrantLock" | "java/util/concurrent/locks/ReadWriteLock" | "java/util/concurrent/locks/ReentrantReadWriteLock" | "java/util/concurrent/locks/ReentrantReadWriteLock$ReadLock" | "java/util/concurrent/locks/ReentrantReadWriteLock$WriteLock" | "java/util/concurrent/locks/StampedLock", _) => return lock_method(name),
        ("java/lang/Thread", _) => return thread_method(name),
        ("java/lang/ThreadLocal" | "java/lang/InheritableThreadLocal" | "java/lang/ScopedValue" | "java/lang/ScopedValue$Carrier", _) => return local_method(name),
        ("java/lang/Throwable" | "java/lang/Exception" | "java/lang/RuntimeException", "addSuppressed" | "setStackTrace" | "fillInStackTrace") => |_, _, args| Ok(if args.len() > 1 { Value::Void } else { args[0].clone() }),
        ("java/lang/Throwable" | "java/lang/Exception" | "java/lang/RuntimeException", "getSuppressed" | "getStackTrace") => |_, _, _| Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), Vec::new()))))),
        ("java/util/Properties" | "java/util/Hashtable" | "java/util/Dictionary", _) => return properties_method(name, descriptor),
        ("java/util/TreeMap" | "java/util/SortedMap" | "java/util/NavigableMap" | "java/util/concurrent/ConcurrentSkipListMap" | "java/util/concurrent/ConcurrentNavigableMap", _) if crate::order::sorted_map_method(name, descriptor).is_some() => return crate::order::sorted_map_method(name, descriptor),
        ("java/util/TreeSet" | "java/util/SortedSet" | "java/util/NavigableSet" | "java/util/concurrent/ConcurrentSkipListSet", _) if crate::order::sorted_set_method(name, descriptor).is_some() => return crate::order::sorted_set_method(name, descriptor),
        ("java/util/HashMap" | "java/util/concurrent/ConcurrentHashMap" | "java/util/WeakHashMap", "<init>") => return Some(hash_map_init),
        ("java/util/IdentityHashMap", "<init>") => return Some(|rt, descriptor, args| {
            let Some(obj) = args[0].r() else { return Err(rt.null_pointer()) };
            obj.replace(Kind::Map(JMap::new()));
            crate::order::identity(rt, &obj);
            if descriptor == "(Ljava/util/Map;)V" {
                for (key, value) in crate::inherit::entries(rt, &args[1])? {
                    map_put(rt, args, &key, &value, false)?;
                }
            }
            Ok(Value::Void)
        }),
        ("java/util/TreeMap" | "java/util/concurrent/ConcurrentSkipListMap", "<init>") => return Some(tree_map_init),
        ("java/util/HashSet", "<init>") => return Some(hash_set_init),
        ("java/util/TreeSet" | "java/util/concurrent/ConcurrentSkipListSet", "<init>") => return Some(tree_set_init),
        ("java/util/HashMap", "newHashMap") => return Some(|rt, _, args| {
            let map = Obj::new(Kind::Map(JMap::new()));
            crate::order::hash_table(rt, &map, crate::order::capacity_for(args[0].i().max(0) as usize).max(1));
            Ok(Value::of(map))
        }),
        ("java/util/HashSet", "newHashSet") => return Some(|rt, _, args| {
            let set = Obj::new(Kind::Set(Vec::new()));
            crate::order::hash_table(rt, &set, crate::order::capacity_for(args[0].i().max(0) as usize).max(1));
            Ok(Value::of(set))
        }),
        ("java/util/Map" | "java/util/HashMap" | "java/util/LinkedHashMap" | "java/util/TreeMap" | "java/util/concurrent/ConcurrentHashMap" | "java/util/AbstractMap" | "java/util/WeakHashMap" | "java/util/concurrent/ConcurrentMap" | "java/util/SortedMap" | "java/util/NavigableMap" | "java/util/SequencedMap" | "java/util/IdentityHashMap" | "java/util/EnumMap" | "java/util/concurrent/ConcurrentSkipListMap", _) => return map_method(name, descriptor),
        ("java/util/Map$Entry", "comparingByKey") => |_, _, args| Ok(comparator(vec![CompareKey { extract: None, kind: b'K', nested: args.first().and_then(Value::r), reversed: false }])),
        ("java/util/Map$Entry", "comparingByValue") => |_, _, args| Ok(comparator(vec![CompareKey { extract: None, kind: b'V', nested: args.first().and_then(Value::r), reversed: false }])),
        ("java/util/Map$Entry" | "java/util/AbstractMap$SimpleEntry" | "java/util/AbstractMap$SimpleImmutableEntry" | "java/util/KeyValueHolder", _) => return entry_method(name),
        ("java/util/concurrent/atomic/AtomicReferenceFieldUpdater" | "java/util/concurrent/atomic/AtomicIntegerFieldUpdater" | "java/util/concurrent/atomic/AtomicLongFieldUpdater", _) => return field_updater_method(name),
        ("java/lang/invoke/VarHandle", "get" | "getVolatile" | "getOpaque" | "getAcquire" | "getPlain" | "set" | "setVolatile" | "setOpaque" | "setRelease" | "getAndSet" | "getAndSetAcquire" | "getAndSetRelease" | "compareAndSet" | "weakCompareAndSet" | "weakCompareAndSetPlain" | "weakCompareAndSetAcquire" | "weakCompareAndSetRelease" | "getAndAdd" | "getAndAddAcquire" | "getAndAddRelease") => {
            return field_updater_method(match name {
                "getVolatile" | "getOpaque" => "get",
                "setVolatile" | "setOpaque" => "set",
                "getAndSetAcquire" | "getAndSetRelease" => "getAndSet",
                "weakCompareAndSetAcquire" | "weakCompareAndSetRelease" => "compareAndSet",
                "getAndAddAcquire" | "getAndAddRelease" => "getAndAdd",
                other => other,
            });
        }
        ("java/util/concurrent/atomic/AtomicReferenceArray" | "java/util/concurrent/atomic/AtomicIntegerArray" | "java/util/concurrent/atomic/AtomicLongArray", _) => return atomic_array_method(owner, name),
        ("java/lang/ref/WeakReference" | "java/lang/ref/SoftReference" | "java/lang/ref/PhantomReference" | "java/lang/ref/Reference", "<init>") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Reference(args.get(1).cloned().unwrap_or_else(Value::null)));
            }
            Ok(Value::Void)
        },
        ("java/lang/ref/WeakReference" | "java/lang/ref/SoftReference" | "java/lang/ref/PhantomReference" | "java/lang/ref/Reference", "get") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let value = match &*obj.borrow() {
                Kind::Reference(value) => value.clone(),
                _ => Value::null(),
            };
            Ok(value)
        },
        ("java/lang/ref/WeakReference" | "java/lang/ref/SoftReference" | "java/lang/ref/PhantomReference" | "java/lang/ref/Reference", "clear") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            if let Kind::Reference(value) = &mut *obj.borrow_mut() {
                *value = Value::null();
            }
            Ok(Value::Void)
        },
        ("java/lang/ref/WeakReference" | "java/lang/ref/SoftReference" | "java/lang/ref/PhantomReference" | "java/lang/ref/Reference", "refersTo") => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let same = match &*obj.borrow() {
                Kind::Reference(Value::R(Some(held))) => args[1].r().is_some_and(|other| other.identity() == held.identity()),
                Kind::Reference(_) => args[1].r().is_none(),
                _ => false,
            };
            Ok(boolean(same))
        },
        ("java/lang/ref/WeakReference" | "java/lang/ref/SoftReference" | "java/lang/ref/PhantomReference" | "java/lang/ref/Reference", "enqueue" | "isEnqueued") => |_, _, _| Ok(boolean(false)),
        ("java/lang/ref/ReferenceQueue", "<init>") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Opaque("java/lang/ref/ReferenceQueue".to_owned()));
            }
            Ok(Value::Void)
        },
        ("java/lang/ref/ReferenceQueue", "poll" | "remove") => |_, _, _| Ok(Value::null()),
        ("java/nio/file/FileSystem", "newWatchService") | ("java/nio/file/FileSystems", "getDefault") => |_, descriptor, _| Ok(Value::of(Obj::new(Kind::Opaque(descriptor.rsplit(")L").next().unwrap_or_default().trim_end_matches(';').to_owned())))),
        ("java/nio/file/FileSystem", "getSeparator") => |_, _, _| Ok(string("/")),
        ("java/nio/file/FileSystem", "getPath") => return crate::io::path_method("java/nio/file/Paths", "get"),
        // File watching: changes made while the server runs are not reported (the watch service never has events).
        ("java/nio/file/WatchService", "poll") => |_, _, _| Ok(Value::null()),
        ("java/nio/file/WatchService", "close") => |_, _, _| Ok(Value::Void),
        ("java/nio/file/WatchService", "take") => |rt, _, _| Err(rt.throwable("java/nio/file/ClosedWatchServiceException", None)),
        ("java/nio/file/Watchable", "register") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/nio/file/WatchKey".to_owned())))),
        ("java/nio/file/WatchKey", "pollEvents") => |_, _, _| Ok(new_list(Vec::new())),
        ("java/nio/file/WatchKey", "reset" | "isValid") => |_, _, _| Ok(boolean(true)),
        ("java/nio/file/WatchKey", "cancel") => |_, _, _| Ok(Value::Void),
        ("java/util/BitSet", _) => return crate::bits::method(name, descriptor),
        ("java/util/HexFormat", _) => return hex_method(name, descriptor),
        ("java/nio/ByteBuffer" | "java/nio/ShortBuffer" | "java/nio/IntBuffer" | "java/nio/LongBuffer" | "java/nio/FloatBuffer" | "java/nio/DoubleBuffer" | "java/nio/MappedByteBuffer", _) => return crate::buffers::method(owner, name, descriptor),
        ("io/netty/util/ResourceLeakDetector", "setLevel" | "setEnabled") => |_, _, _| Ok(Value::Void),
        ("java/text/DecimalFormatSymbols", "getInstance" | "<init>") => |_, _, args| {
            if let Some(obj) = args.first().and_then(Value::r)
                && matches!(&*obj.borrow(), Kind::Uninit(_))
            {
                obj.replace(Kind::Opaque("java/text/DecimalFormatSymbols".to_owned()));
                return Ok(Value::Void);
            }
            Ok(Value::of(Obj::new(Kind::Opaque("java/text/DecimalFormatSymbols".to_owned()))))
        },
        ("java/text/DecimalFormatSymbols", "getDecimalSeparator") => |_, _, _| Ok(Value::I(i32::from(b'.'))),
        ("java/text/DecimalFormatSymbols", "getGroupingSeparator") => |_, _, _| Ok(Value::I(i32::from(b','))),
        ("java/text/DecimalFormatSymbols", "getMinusSign") => |_, _, _| Ok(Value::I(i32::from(b'-'))),
        ("java/text/DecimalFormatSymbols", "setDecimalSeparator" | "setGroupingSeparator" | "setMinusSign") => |_, _, _| Ok(Value::Void),
        ("net/fabricmc/fabric/api/registry/LandPathTypeRegistry" | "net/fabricmc/fabric/api/registry/FlammableBlockRegistry" | "net/fabricmc/fabric/api/registry/CompostingChanceRegistry" | "net/fabricmc/fabric/api/registry/StrippableBlockRegistry" | "net/fabricmc/fabric/api/registry/TillableBlockRegistry" | "net/fabricmc/fabric/api/registry/FuelRegistryEvents" | "net/fabricmc/fabric/api/registry/OxidizableBlocksRegistry" | "net/fabricmc/fabric/api/registry/SculkSensorFrequencyRegistry" | "net/fabricmc/fabric/api/registry/VillagerInteractionRegistries" | "net/fabricmc/fabric/api/registry/VillagerPlantableRegistry", "register" | "registerDynamic" | "add" | "registerWaxableBlockPair" | "registerOxidizableBlockPair" | "registerFood" | "registerCollectable" | "registerCompostable" | "registerGiftLootTable" | "registerPlantable") => |rt, _, args| {
            // Fabric's content registries: recorded for the game rules they feed (fuel, composting, paths...).
            rt.state.warned.insert(format!("content registry {}", args.len()));
            Ok(Value::Void)
        },
        ("net/fabricmc/fabric/api/registry/FlammableBlockRegistry" | "net/fabricmc/fabric/api/registry/CompostingChanceRegistry", "getDefaultInstance" | "getInstance") => |_, descriptor, _| {
            Ok(Value::of(Obj::new(Kind::Opaque(descriptor.trim_start_matches("()L").trim_start_matches("(Lnet/minecraft/world/level/block/Block;)L").trim_end_matches(';').to_owned()))))
        },
        ("java/nio/ByteOrder", "nativeOrder") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/nio/ByteOrder.LITTLE_ENDIAN".to_owned())))),
        ("java/nio/CharBuffer" | "java/nio/Buffer", _) => return crate::io::char_buffer_method(name, descriptor).or_else(|| crate::buffers::method(owner, name, descriptor)),
        ("java/math/BigInteger" | "java/math/BigDecimal", _) => return crate::bignum::method(owner, name, descriptor),
        ("java/text/DecimalFormat" | "java/text/NumberFormat", _) => return crate::numfmt::method(name, descriptor),
        // A spliterator is an iterator over what the collection holds now.
        (_, "spliterator") if descriptor.starts_with("()Ljava/util/Spliterator") => {
            let native: Native = |rt, _, args| {
                let receiver = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
                let is_instance = matches!(&*receiver.borrow(), Kind::Instance { .. });
                let items = if is_instance { crate::inherit::elements(rt, &args[0])? } else { list_items(rt, args)?.1 };
                Ok(Value::of(Obj::new(Kind::Iter { items, at: 0, source: None, removed: 0 })))
            };
            return Some(native);
        }
        // A stream over a spliterator: the spliterator is drained into the stream at once.
        ("java/util/stream/StreamSupport", "stream" | "intStream" | "longStream" | "doubleStream") => {
            let native: Native = |rt, descriptor, args| {
                let spliterator = args.first().cloned().unwrap_or_default();
                if descriptor.starts_with("(Ljava/util/function/Supplier;") {
                    return Err(rt.unsupported("StreamSupport with a spliterator supplier"));
                }
                // A spliterator Calcite made is the iterator it already is.
                if let Some(obj) = spliterator.r() {
                    let remaining = match &*obj.borrow() {
                        Kind::Iter { items, at, .. } => Some(items[(*at).min(items.len())..].to_vec()),
                        _ => None,
                    };
                    if let Some(items) = remaining {
                        return Ok(Value::of(Obj::new(Kind::Stream(items))));
                    }
                }
                let list = Obj::new(Kind::List(Vec::new()));
                let consumer = Value::of(Obj::new(Kind::Composite(crate::value::Composite::Collect(list.clone()))));
                let (owner, consumer_type): (&'static str, &'static str) = match descriptor {
                    d if d.starts_with("(Ljava/util/Spliterator$OfInt;") => ("java/util/Spliterator$OfInt", "(Ljava/util/function/IntConsumer;)V"),
                    d if d.starts_with("(Ljava/util/Spliterator$OfLong;") => ("java/util/Spliterator$OfLong", "(Ljava/util/function/LongConsumer;)V"),
                    d if d.starts_with("(Ljava/util/Spliterator$OfDouble;") => ("java/util/Spliterator$OfDouble", "(Ljava/util/function/DoubleConsumer;)V"),
                    _ => ("java/util/Spliterator", "(Ljava/util/function/Consumer;)V"),
                };
                rt.invoke(Call::Interface, owner, "forEachRemaining", consumer_type, &[spliterator, consumer])?;
                let items = match &*list.borrow() {
                    Kind::List(items) => items.clone(),
                    _ => Vec::new(),
                };
                Ok(Value::of(Obj::new(Kind::Stream(items))))
            };
            return Some(native);
        }
        ("java/util/Stack" | "java/util/Vector", _) => return stack_method(name, descriptor).or_else(|| collection_method("java/util/ArrayList", name, descriptor)),
        ("java/util/EnumSet", "noneOf") => |_, _, _| Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
        ("java/util/EnumSet", "allOf") => |rt, _, args| {
            let class = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(name) => name.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            let class = crate::cache::intern(&class);
            let returns = crate::cache::intern(&format!("()[L{class};"));
            let values = rt.invoke(Call::Static, class, "values", returns, &[])?;
            let items = match values.r() {
                Some(array) => match &*array.borrow() {
                    Kind::Array(array) => array.values(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            Ok(Value::of(Obj::new(Kind::Set(items))))
        },
        ("java/util/EnumSet", "of") => |_, _, args| {
            let mut items = Vec::new();
            for value in args.iter().flat_map(|value| match value.r() {
                Some(obj) if matches!(&*obj.borrow(), Kind::Array(_)) => match &*obj.borrow() {
                    Kind::Array(array) => array.values(),
                    _ => Vec::new(),
                },
                _ => vec![value.clone()],
            }) {
                if !items.iter().any(|item: &Value| item.r().zip(value.r()).is_some_and(|(left, right)| left.same(&right))) {
                    items.push(value);
                }
            }
            Ok(Value::of(Obj::new(Kind::Set(items))))
        },
        ("java/util/EnumSet", "copyOf") => |rt, _, args| Ok(Value::of(Obj::new(Kind::Set(crate::inherit::elements(rt, &args[0])?)))),
        ("java/util/List" | "java/util/ArrayList" | "java/util/LinkedList" | "java/util/Collection" | "java/util/AbstractList" | "java/util/Set" | "java/util/HashSet" | "java/util/LinkedHashSet" | "java/util/TreeSet" | "java/lang/Iterable" | "java/util/concurrent/CopyOnWriteArrayList" | "java/util/Deque" | "java/util/ArrayDeque" | "java/util/Queue" | "java/util/SortedSet" | "java/util/NavigableSet" | "java/util/SequencedCollection" | "java/util/SequencedSet" | "java/util/AbstractSet" | "java/util/AbstractCollection" | "java/util/concurrent/CopyOnWriteArraySet" | "java/util/concurrent/ConcurrentLinkedQueue" | "java/util/concurrent/ConcurrentLinkedDeque" | "java/util/PriorityQueue" | "java/util/concurrent/LinkedBlockingQueue" | "java/util/concurrent/ConcurrentSkipListSet" | "java/util/EnumSet", _) => return collection_method(owner, name, descriptor),
        ("java/util/Iterator" | "java/util/ListIterator", _) => return iterator_method(name),
        ("java/util/Enumeration", "hasMoreElements") => return iterator_method("hasNext"),
        ("java/util/Enumeration", "nextElement") => return iterator_method("next"),
        ("java/util/Enumeration", "asIterator") => |_, _, args| Ok(args[0].clone()),
        ("java/lang/Runtime", "getRuntime") => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/Runtime".to_owned())))),
        ("java/lang/Runtime", "availableProcessors") => |_, _, _| Ok(Value::I(std::thread::available_parallelism().map_or(1, |count| count.get() as i32))),
        ("java/lang/Runtime", "maxMemory") => |_, _, _| Ok(Value::J(i64::MAX)),
        ("java/lang/Runtime", "totalMemory" | "freeMemory") => |_, _, _| Ok(Value::J(1 << 30)),
        ("java/lang/Runtime", "gc" | "runFinalization") => |_, _, _| Ok(Value::Void),
        ("java/lang/Appendable", "append") => |rt, descriptor, args| {
            // A StringBuilder, a writer or a CharBuffer, by what the object is.
            let receiver = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let class = rt.class_name_static(&receiver);
            let returned = match class {
                "java/lang/StringBuilder" | "java/lang/StringBuffer" => descriptor.replace(")Ljava/lang/Appendable;", ")Ljava/lang/StringBuilder;"),
                _ => descriptor.replace(")Ljava/lang/Appendable;", ")Ljava/io/Writer;"),
            };
            let returned = crate::cache::intern(&returned);
            rt.invoke(Call::Virtual, class, "append", returned, args)
        },
        ("java/util/Arrays", _) => return arrays_method(name),
        ("java/util/Collections", _) => return collections_method(name),
        _ => return None,
    };
    Some(native)
}

#[allow(clippy::too_many_lines)]
fn string_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("getChars", "(II[CI)V") => |rt, _, args| {
            let units: Vec<u16> = receiver_str(rt, args)?.encode_utf16().collect();
            let (begin, end, at) = (args[1].i(), args[2].i(), args[4].i());
            let target = args[3].r().ok_or_else(|| rt.null_pointer())?;
            let mut target = target.borrow_mut();
            let Kind::Array(Array::Char(chars)) = &mut *target else { return Err(rt.throwable("java/lang/ArrayStoreException", None)) };
            if begin < 0 || begin > end || end as usize > units.len() || at < 0 || at as usize + (end - begin) as usize > chars.len() {
                return Err(rt.throwable("java/lang/StringIndexOutOfBoundsException", Some(format!("begin {begin}, end {end}, length {}", units.len()))));
            }
            chars[at as usize..at as usize + (end - begin) as usize].copy_from_slice(&units[begin as usize..end as usize]);
            Ok(Value::Void)
        },
        ("<init>", "()V") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(String::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", "(Ljava/lang/String;)V") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(arg_str(args, 1).unwrap_or_default()));
            }
            Ok(Value::Void)
        },
        ("<init>", "([CII)V") => |rt, _, args| {
            let units = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Char(units)) => units.clone(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let (offset, count) = (args[2].i(), args[3].i());
            if offset < 0 || count < 0 || (offset + count) as usize > units.len() {
                return Err(rt.throwable("java/lang/StringIndexOutOfBoundsException", Some(format!("offset {offset}, count {count}, length {}", units.len()))));
            }
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(from_utf16(&units[offset as usize..(offset + count) as usize])));
            }
            Ok(Value::Void)
        },
        ("<init>", "(Ljava/lang/StringBuilder;)V" | "(Ljava/lang/StringBuffer;)V") => |rt, _, args| {
            let text = args[1].r().map(|obj| text_of(rt, &obj)).ok_or_else(|| rt.null_pointer())?;
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(text));
            }
            Ok(Value::Void)
        },
        ("<init>", "([BII)V" | "([BIILjava/nio/charset/Charset;)V" | "([BIILjava/lang/String;)V") => |rt, _, args| {
            let bytes: Vec<u8> = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let (offset, length) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
            let slice = &bytes[offset.min(bytes.len())..(offset + length).min(bytes.len())];
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(String::from_utf8_lossy(slice).into_owned()));
            }
            Ok(Value::Void)
        },
        ("<init>", "([III)V") => |rt, _, args| {
            let points: Vec<i32> = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Int(points)) => points.clone(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let (offset, count) = (args[2].i().max(0) as usize, args[3].i().max(0) as usize);
            let text: String = points[offset.min(points.len())..(offset + count).min(points.len())].iter().filter_map(|point| char::from_u32(*point as u32)).collect();
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(text));
            }
            Ok(Value::Void)
        },
        ("<init>", "([C)V") => |_, _, args| {
            let units = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Char(units)) => units.clone(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(from_utf16(&units)));
            }
            Ok(Value::Void)
        },
        ("length", _) => |rt, _, args| Ok(Value::I(utf16(&receiver_str(rt, args)?).len() as i32)),
        ("isEmpty", _) => |rt, _, args| Ok(boolean(receiver_str(rt, args)?.is_empty())),
        ("isBlank", _) => |rt, _, args| Ok(boolean(receiver_str(rt, args)?.trim().is_empty())),
        ("charAt", _) => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let index = args[1].i();
            let at = usize::try_from(index).ok().filter(|at| *at < units.len()).ok_or_else(|| index_error(rt, format!("Index {index} out of bounds for length {}", units.len())))?;
            Ok(Value::I(i32::from(units[at])))
        },
        ("equals", _) => |rt, _, args| equals(rt, &args[0], &args[1]).map(boolean),
        ("equalsIgnoreCase", _) => |rt, _, args| Ok(boolean(arg_str(args, 1).is_some_and(|other| other.to_lowercase() == receiver_str(rt, args).unwrap_or_default().to_lowercase()))),
        ("hashCode", _) => |rt, _, args| Ok(Value::I(string_hash(&receiver_str(rt, args)?))),
        ("compareTo", _) => |rt, _, args| {
            let left = utf16(&receiver_str(rt, args)?);
            let right = utf16(&arg_str(args, 1).ok_or_else(|| rt.null_pointer())?);
            for (a, b) in left.iter().zip(&right) {
                if a != b {
                    return Ok(Value::I(i32::from(*a) - i32::from(*b)));
                }
            }
            Ok(Value::I(left.len() as i32 - right.len() as i32))
        },
        ("startsWith", _) => |rt, _, args| Ok(boolean(receiver_str(rt, args)?.starts_with(&arg_str(args, 1).unwrap_or_default()))),
        ("endsWith", _) => |rt, _, args| Ok(boolean(receiver_str(rt, args)?.ends_with(&arg_str(args, 1).unwrap_or_default()))),
        ("contains", _) => |rt, _, args| {
            let needle = args[1].r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
            Ok(boolean(receiver_str(rt, args)?.contains(&needle)))
        },
        ("indexOf", "(Ljava/lang/String;)I") => |rt, _, args| {
            let text = receiver_str(rt, args)?;
            let needle = arg_str(args, 1).unwrap_or_default();
            Ok(Value::I(text.find(&needle).map_or(-1, |at| utf16(&text[..at]).len() as i32)))
        },
        // indexOf / lastIndexOf with a starting index, for a string or a character, in UTF-16 units.
        ("indexOf", "(Ljava/lang/String;I)I" | "(II)I") => |rt, descriptor, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let needle: Vec<u16> = if descriptor.starts_with("(I") { char_units(args[1].i()) } else { utf16(&arg_str(args, 1).ok_or_else(|| rt.null_pointer())?) };
            let from = args[2].i().max(0) as usize;
            Ok(Value::I(find_units(&units, &needle, from, false)))
        },
        ("lastIndexOf", "(Ljava/lang/String;I)I" | "(II)I") => |rt, descriptor, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let needle: Vec<u16> = if descriptor.starts_with("(I") { char_units(args[1].i()) } else { utf16(&arg_str(args, 1).ok_or_else(|| rt.null_pointer())?) };
            let from = args[2].i();
            if from < 0 {
                return Ok(Value::I(-1));
            }
            Ok(Value::I(find_units(&units, &needle, from as usize, true)))
        },
        ("lastIndexOf", "(I)I") => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            Ok(Value::I(find_units(&units, &char_units(args[1].i()), units.len(), true)))
        },
        ("indexOf", "(I)I") => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            Ok(Value::I(units.iter().position(|unit| i32::from(*unit) == args[1].i()).map_or(-1, |at| at as i32)))
        },
        ("lastIndexOf", "(Ljava/lang/String;)I") => |rt, _, args| {
            let text = receiver_str(rt, args)?;
            let needle = arg_str(args, 1).unwrap_or_default();
            Ok(Value::I(text.rfind(&needle).map_or(-1, |at| utf16(&text[..at]).len() as i32)))
        },
        ("substring", "(I)Ljava/lang/String;") => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let from = args[1].i();
            if from < 0 || from as usize > units.len() {
                return Err(index_error(rt, format!("begin {from}, end {}, length {}", units.len(), units.len())));
            }
            Ok(string(from_utf16(&units[from as usize..])))
        },
        ("substring", "(II)Ljava/lang/String;") => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let (from, to) = (args[1].i(), args[2].i());
            if from < 0 || to < from || to as usize > units.len() {
                return Err(index_error(rt, format!("begin {from}, end {to}, length {}", units.len())));
            }
            Ok(string(from_utf16(&units[from as usize..to as usize])))
        },
        ("trim" | "strip", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.trim())),
        ("toLowerCase", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.to_lowercase())),
        ("toUpperCase", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.to_uppercase())),
        ("replace", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;") => |rt, _, args| {
            let from = args[1].r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
            let to = args[2].r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
            Ok(string(receiver_str(rt, args)?.replace(&from, &to)))
        },
        ("replace", "(CC)Ljava/lang/String;") => |rt, _, args| {
            let from = char::from_u32(args[1].i() as u32).unwrap_or_default();
            let to = char::from_u32(args[2].i() as u32).unwrap_or_default();
            Ok(string(receiver_str(rt, args)?.replace(from, &to.to_string())))
        },
        ("split" | "matches" | "replaceAll" | "replaceFirst", _) => return crate::regex::string_method(name, descriptor),
        ("getBytes", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Array(Array::Byte(receiver_str(rt, args)?.into_bytes().into_iter().map(|byte| byte as i8).collect()))))),
        ("<init>", "([BLjava/nio/charset/Charset;)V" | "([B)V" | "([BLjava/lang/String;)V") => |_, _, args| {
            let bytes: Vec<u8> = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Str(String::from_utf8_lossy(&bytes).into_owned()));
            }
            Ok(Value::Void)
        },
        ("lines", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(receiver_str(rt, args)?.lines().map(string).collect())))),
        ("chars", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(utf16(&receiver_str(rt, args)?).into_iter().map(|unit| Value::I(i32::from(unit))).collect())))),
        ("codePoints", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(receiver_str(rt, args)?.chars().map(|c| Value::I(c as i32)).collect())))),
        ("stripLeading", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.trim_start())),
        ("stripTrailing", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.trim_end())),
        ("codePointAt", _) => |rt, _, args| {
            let units = utf16(&receiver_str(rt, args)?);
            let at = usize::try_from(args[1].i()).ok().filter(|at| *at < units.len()).ok_or_else(|| index_error(rt, format!("Index {} out of bounds for length {}", args[1].i(), units.len())))?;
            Ok(Value::I(i32::from(units[at])))
        },
        ("compareToIgnoreCase", _) => |rt, _, args| {
            let left = receiver_str(rt, args)?.to_lowercase();
            let right = arg_str(args, 1).unwrap_or_default().to_lowercase();
            Ok(Value::I(left.cmp(&right) as i32))
        },
        ("regionMatches", _) => |_, _, _| Ok(boolean(false)),
        ("contentEquals", _) => |rt, _, args| {
            let other = args[1].r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
            Ok(boolean(receiver_str(rt, args)? == other))
        },
        ("subSequence", _) => |rt, _, args| {
            let units: Vec<u16> = receiver_str(rt, args)?.encode_utf16().collect();
            let (start, end) = (args[1].i(), args[2].i());
            if start < 0 || end as usize > units.len() || start > end {
                return Err(rt.throwable("java/lang/StringIndexOutOfBoundsException", Some(format!("begin {start}, end {end}, length {}", units.len()))));
            }
            Ok(string(from_utf16(&units[start as usize..end as usize])))
        },
        ("concat", _) => |rt, _, args| {
            let mut text = receiver_str(rt, args)?;
            text.push_str(&arg_str(args, 1).ok_or_else(|| rt.null_pointer())?);
            Ok(string(text))
        },
        ("repeat", _) => |rt, _, args| Ok(string(receiver_str(rt, args)?.repeat(args[1].i().max(0) as usize))),
        ("toCharArray", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Array(Array::Char(utf16(&receiver_str(rt, args)?)))))),
        ("toString" | "intern", _) => |_, _, args| Ok(args[0].clone()),
        ("valueOf" | "copyValueOf", descriptor) => match descriptor.as_bytes()[1] {
            b'Z' => |_, _, args| Ok(string(if args[0].z() { "true" } else { "false" })),
            b'C' => |rt, _, args| rt.stringify(b'C', &args[0]).map(string),
            b'J' => |_, _, args| Ok(string(args[0].j().to_string())),
            b'F' => |rt, _, args| rt.stringify(b'F', &args[0]).map(string),
            b'D' => |rt, _, args| rt.stringify(b'D', &args[0]).map(string),
            b'L' | b'[' => |rt, _, args| rt.stringify(b'L', &args[0]).map(string),
            _ => |_, _, args| Ok(string(args[0].i().to_string())),
        },
        ("format", _) => |rt, _, args| {
            let pattern = arg_str(args, 0).unwrap_or_default();
            let values = varargs(args, 1);
            format_java(rt, &pattern, &values).map(string)
        },
        ("formatted", _) => |rt, _, args| {
            let pattern = receiver_str(rt, args)?;
            let values = varargs(args, 1);
            format_java(rt, &pattern, &values).map(string)
        },
        ("join", _) => |rt, _, args| {
            let separator = args[0].r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
            let items = varargs(args, 1);
            let items = match items.as_slice() {
                [Value::R(Some(single))] if matches!(&*single.borrow(), Kind::List(_) | Kind::Set(_) | Kind::MapView(..)) => list_items(rt, &[Value::of(single.clone())])?.1,
                _ => items,
            };
            let parts: Vec<String> = items.iter().map(|item| text_of_value(rt, item)).collect();
            Ok(string(parts.join(&separator)))
        },
        _ => return None,
    };
    Some(native)
}

fn builder_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "()V" | "(I)V") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Builder(String::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, _, args| {
            let start = args[1].r().map(|obj| text_of(rt, &obj)).unwrap_or_else(|| "null".to_owned());
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Builder(start));
            }
            Ok(Value::Void)
        },
        ("append", descriptor) => {
            let kind = descriptor.as_bytes()[1];
            match kind {
                b'Z' => |rt, _, args| append(rt, b'Z', args),
                b'C' => |rt, _, args| append(rt, b'C', args),
                b'J' => |rt, _, args| append(rt, b'J', args),
                b'F' => |rt, _, args| append(rt, b'F', args),
                b'D' => |rt, _, args| append(rt, b'D', args),
                b'L' | b'[' => |rt, _, args| append(rt, b'L', args),
                _ => |rt, _, args| append(rt, b'I', args),
            }
        }
        ("toString", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(string(text_of(rt, &obj)))
        },
        ("length", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(Value::I(utf16(&text_of(rt, &obj)).len() as i32))
        },
        ("isEmpty", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(boolean(text_of(rt, &obj).is_empty()))
        },
        ("reverse", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let reversed: String = text_of(rt, &obj).chars().rev().collect();
            obj.replace(Kind::Builder(reversed));
            Ok(args[0].clone())
        },
        ("setLength", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let mut units = utf16(&text_of(rt, &obj));
            units.resize(args[1].i().max(0) as usize, 0);
            obj.replace(Kind::Builder(from_utf16(&units)));
            Ok(Value::Void)
        },
        ("setCharAt", _) => |rt, _, args| {
            edit_builder(rt, args, |units, args| {
                let at = builder_index(args[1].i(), units.len(), false)?;
                units[at] = args[2].i() as u16;
                Ok(())
            })?;
            Ok(Value::Void)
        },
        ("deleteCharAt", _) => |rt, _, args| {
            edit_builder(rt, args, |units, args| {
                let at = builder_index(args[1].i(), units.len(), false)?;
                units.remove(at);
                Ok(())
            })?;
            Ok(args[0].clone())
        },
        ("delete", _) => |rt, _, args| {
            edit_builder(rt, args, |units, args| {
                let start = builder_index(args[1].i(), units.len(), true)?;
                let end = (args[2].i().max(0) as usize).min(units.len());
                if start > end {
                    return Err(format!("start {start}, end {end}, length {}", units.len()));
                }
                units.drain(start..end);
                Ok(())
            })?;
            Ok(args[0].clone())
        },
        ("replace", "(IILjava/lang/String;)Ljava/lang/StringBuilder;" | "(IILjava/lang/String;)Ljava/lang/StringBuffer;") => |rt, _, args| {
            let replacement = utf16(&arg_str(args, 3).unwrap_or_default());
            edit_builder(rt, args, move |units, args| {
                let start = builder_index(args[1].i(), units.len(), true)?;
                let end = (args[2].i().max(0) as usize).min(units.len()).max(start);
                units.splice(start..end, replacement.iter().copied());
                Ok(())
            })?;
            Ok(args[0].clone())
        },
        ("insert", _) => |rt, descriptor, args| {
            // insert(offset, value): the value as append would write it.
            let kind = descriptor.as_bytes()[2];
            let text = match args[2].r().and_then(|arg| match &*arg.borrow() {
                Kind::Array(Array::Char(units)) => Some(String::from_utf16_lossy(units)),
                _ => None,
            }) {
                Some(chars) => chars,
                None => rt.stringify(if kind == b'[' { b'L' } else { kind }, &args[2])?,
            };
            let inserted = utf16(&text);
            edit_builder(rt, args, move |units, args| {
                let at = builder_index(args[1].i(), units.len(), true)?;
                units.splice(at..at, inserted.iter().copied());
                Ok(())
            })?;
            Ok(args[0].clone())
        },
        ("appendCodePoint", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let text = char::from_u32(args[1].i() as u32).map(String::from).unwrap_or_default();
            if let Kind::Builder(existing) = &mut *obj.borrow_mut() {
                existing.push_str(&text);
            }
            Ok(args[0].clone())
        },
        ("capacity", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(Value::I((utf16(&text_of(rt, &obj)).len() + 16) as i32))
        },
        ("ensureCapacity" | "trimToSize", _) => |_, _, _| Ok(Value::Void),
        _ => return None,
    };
    Some(native)
}

/// An index into a builder: within it, or (for insertions and range starts) at its end.
fn builder_index(index: i32, length: usize, end_allowed: bool) -> Result<usize, String> {
    usize::try_from(index).ok().filter(|at| *at < length || (end_allowed && *at == length)).ok_or_else(|| format!("index {index},length {length}"))
}

/// Changes a builder's UTF-16 units; an index problem becomes Java's exception.
fn edit_builder(rt: &mut Rt<'_>, args: &[Value], change: impl FnOnce(&mut Vec<u16>, &[Value]) -> Result<(), String>) -> JResult<()> {
    let obj = receiver(rt, args)?;
    let mut units = utf16(&text_of(rt, &obj));
    change(&mut units, args).map_err(|message| rt.throwable("java/lang/StringIndexOutOfBoundsException", Some(message)))?;
    obj.replace(Kind::Builder(from_utf16(&units)));
    Ok(())
}

fn append(rt: &mut Rt<'_>, kind: u8, args: &[Value]) -> JResult<Value> {
    let obj = receiver(rt, args)?;
    let chars = args[1].r().and_then(|arg| match &*arg.borrow() {
        Kind::Array(Array::Char(units)) => Some(String::from_utf16_lossy(units)),
        _ => None,
    });
    let mut text = match chars {
        Some(chars) => chars,
        None => rt.stringify(kind, &args[1])?,
    };
    if args.len() == 4 {
        // `append(CharSequence, start, end)` or `append(char[], offset, length)`.
        let units: Vec<u16> = text.encode_utf16().collect();
        let is_chars = args[1].r().is_some_and(|arg| matches!(&*arg.borrow(), Kind::Array(_)));
        let start = args[2].i().max(0) as usize;
        let end = if is_chars { start + args[3].i().max(0) as usize } else { args[3].i().max(0) as usize };
        if start > end || end > units.len() {
            return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("start {start}, end {end}, length {}", units.len()))));
        }
        text = String::from_utf16_lossy(&units[start..end]);
    }
    if let Kind::Builder(existing) = &mut *obj.borrow_mut() {
        existing.push_str(&text);
    }
    Ok(args[0].clone())
}

#[allow(clippy::too_many_lines)]
fn number_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        (_, "valueOf") if !descriptor.starts_with("(Ljava/lang/String;") => match owner {
            "java/lang/Long" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Long(args[0].j()))))),
            "java/lang/Double" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Double(args[0].d()))))),
            "java/lang/Float" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Float(args[0].f()))))),
            "java/lang/Boolean" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Bool(args[0].z()))))),
            "java/lang/Character" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Char(args[0].i() as u16))))),
            "java/lang/Short" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Short(args[0].i() as i16))))),
            "java/lang/Byte" => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Byte(args[0].i() as i8))))),
            _ => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Int(args[0].i()))))),
        },
        ("java/lang/Integer", "parseInt" | "valueOf") => |rt, descriptor, args| {
            let radix = if descriptor.contains("I)") { args[1].i() as u32 } else { 10 };
            let value = parse_int(rt, arg_str(args, 0), radix)?;
            Ok(if descriptor.ends_with(")I") { Value::I(value) } else { Value::of(Obj::new(Kind::Boxed(Boxed::Int(value)))) })
        },
        ("java/lang/Long", "parseLong" | "valueOf") => |rt, descriptor, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            let value = text.parse::<i64>().map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))))?;
            Ok(if descriptor.ends_with(")J") { Value::J(value) } else { Value::of(Obj::new(Kind::Boxed(Boxed::Long(value)))) })
        },
        ("java/lang/Double", "parseDouble" | "valueOf") => |rt, descriptor, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            let value = text.trim().parse::<f64>().map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))))?;
            Ok(if descriptor.ends_with(")D") { Value::D(value) } else { Value::of(Obj::new(Kind::Boxed(Boxed::Double(value)))) })
        },
        ("java/lang/Float", "parseFloat") => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            text.trim().parse::<f32>().map(Value::F).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))))
        },
        ("java/lang/Character", "toChars") => |_, _, args| Ok(Value::of(Obj::new(Kind::Array(Array::Char(char_units(args[0].i())))))),
        ("java/lang/Character", "charCount") => |_, _, args| Ok(Value::I(if args[0].i() >= 0x10000 { 2 } else { 1 })),
        ("java/lang/Character", "toCodePoint") => |_, _, args| Ok(Value::I(((args[0].i() - 0xD800) << 10) + (args[1].i() - 0xDC00) + 0x10000)),
        ("java/lang/Character", "isSupplementaryCodePoint") => |_, _, args| Ok(boolean((0x10000..=0x10FFFF).contains(&args[0].i()))),
        ("java/lang/Boolean", "getBoolean") => |_, _, args| Ok(boolean(arg_str(args, 0).and_then(|key| system_property(&key)).is_some_and(|text| text.eq_ignore_ascii_case("true")))),
        ("java/lang/Integer", "getInteger") => |_, _, args| {
            let found = arg_str(args, 0).and_then(|key| system_property(&key)).and_then(|text| text.trim().parse::<i32>().ok());
            Ok(match (found, args.get(1)) {
                (Some(found), Some(Value::I(_))) => Value::I(found),
                (Some(found), _) => Value::of(Obj::new(Kind::Boxed(Boxed::Int(found)))),
                (None, Some(fallback)) => fallback.clone(),
                (None, None) => Value::null(),
            })
        },
        ("java/lang/Boolean", "parseBoolean") => |_, _, args| Ok(boolean(arg_str(args, 0).is_some_and(|text| text.eq_ignore_ascii_case("true")))),
        ("java/lang/Boolean", "valueOf") => |_, _, args| Ok(Value::of(Obj::new(Kind::Boxed(Boxed::Bool(arg_str(args, 0).is_some_and(|text| text.eq_ignore_ascii_case("true"))))))),
        ("java/lang/Short", "parseShort" | "valueOf") => |rt, descriptor, args| {
            let radix = if descriptor.contains("I)") { args[1].i() as u32 } else { 10 };
            let text = arg_str(args, 0);
            let value = parse_int(rt, text.clone(), radix)?;
            let value = i16::try_from(value).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("Value out of range. Value:\"{}\" Radix:{radix}", text.unwrap_or_default()))))?;
            Ok(if descriptor.ends_with(")S") { Value::I(i32::from(value)) } else { Value::of(Obj::new(Kind::Boxed(Boxed::Short(value)))) })
        },
        ("java/lang/Byte", "parseByte" | "valueOf") => |rt, descriptor, args| {
            let radix = if descriptor.contains("I)") { args[1].i() as u32 } else { 10 };
            let text = arg_str(args, 0);
            let value = parse_int(rt, text.clone(), radix)?;
            let value = i8::try_from(value).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("Value out of range. Value:\"{}\" Radix:{radix}", text.unwrap_or_default()))))?;
            Ok(if descriptor.ends_with(")B") { Value::I(i32::from(value)) } else { Value::of(Obj::new(Kind::Boxed(Boxed::Byte(value)))) })
        },
        ("java/lang/Float", "valueOf") => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            text.trim().parse::<f32>().map(|value| Value::of(Obj::new(Kind::Boxed(Boxed::Float(value))))).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("For input string: \"{text}\""))))
        },
        ("java/lang/Byte" | "java/lang/Short", "compare") => |_, _, args| Ok(Value::I(args[0].i() - args[1].i())),
        ("java/lang/Byte", "toUnsignedInt") => |_, _, args| Ok(Value::I(args[0].i() & 0xFF)),
        ("java/lang/Short", "toUnsignedInt") => |_, _, args| Ok(Value::I(args[0].i() & 0xFFFF)),
        ("java/lang/Boolean", "compare") => |_, _, args| Ok(Value::I(i32::from(args[0].z()) - i32::from(args[1].z()))),
        ("java/lang/Float", "compare") => |_, _, args| Ok(Value::I(java_compare(f64::from(args[0].f()), f64::from(args[1].f())))),
        ("java/lang/Integer", "compareUnsigned") => |_, _, args| Ok(Value::I((args[0].i() as u32).cmp(&(args[1].i() as u32)) as i32)),
        ("java/lang/Long", "compareUnsigned") => |_, _, args| Ok(Value::I((args[0].j() as u64).cmp(&(args[1].j() as u64)) as i32)),
        ("java/lang/Integer", "divideUnsigned") => |rt, _, args| (args[0].i() as u32).checked_div(args[1].i() as u32).map(|value| Value::I(value as i32)).ok_or_else(|| rt.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned()))),
        ("java/lang/Integer", "remainderUnsigned") => |rt, _, args| (args[0].i() as u32).checked_rem(args[1].i() as u32).map(|value| Value::I(value as i32)).ok_or_else(|| rt.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned()))),
        ("java/lang/Integer", "toUnsignedString") => |_, _, args| Ok(string((args[0].i() as u32).to_string())),
        ("java/lang/Long", "toUnsignedString") => |_, _, args| Ok(string((args[0].j() as u64).to_string())),
        ("java/lang/Long", "toBinaryString") => |_, _, args| Ok(string(format!("{:b}", args[0].j() as u64))),
        ("java/lang/Long", "toOctalString") => |_, _, args| Ok(string(format!("{:o}", args[0].j() as u64))),
        ("java/lang/Integer", "toOctalString") => |_, _, args| Ok(string(format!("{:o}", args[0].i() as u32))),
        ("java/lang/Integer", "lowestOneBit") => |_, _, args| Ok(Value::I(args[0].i() & args[0].i().wrapping_neg())),
        ("java/lang/Long", "lowestOneBit") => |_, _, args| Ok(Value::J(args[0].j() & args[0].j().wrapping_neg())),
        ("java/lang/Long", "highestOneBit") => |_, _, args| Ok(Value::J(if args[0].j() == 0 { 0 } else { (1u64 << (63 - (args[0].j() as u64).leading_zeros())) as i64 })),
        ("java/lang/Integer", "rotateRight") => |_, _, args| Ok(Value::I(args[0].i().rotate_right(args[1].i() as u32 & 31))),
        ("java/lang/Long", "rotateRight") => |_, _, args| Ok(Value::J(args[0].j().rotate_right(args[1].i() as u32 & 63))),
        ("java/lang/Integer", "reverseBytes") => |_, _, args| Ok(Value::I(args[0].i().swap_bytes())),
        ("java/lang/Long", "reverseBytes") => |_, _, args| Ok(Value::J(args[0].j().swap_bytes())),
        ("java/lang/Long", "reverse") => |_, _, args| Ok(Value::J(args[0].j().reverse_bits())),
        ("java/lang/Integer", "signum") => |_, _, args| Ok(Value::I(args[0].i().signum())),
        ("java/lang/Integer" | "java/lang/Long" | "java/lang/Double" | "java/lang/Float", "sum") => |_, descriptor, args| Ok(match descriptor.as_bytes()[1] {
            b'J' => Value::J(args[0].j().wrapping_add(args[1].j())),
            b'D' => Value::D(args[0].d() + args[1].d()),
            b'F' => Value::F(args[0].f() + args[1].f()),
            _ => Value::I(args[0].i().wrapping_add(args[1].i())),
        }),
        (_, "intValue" | "booleanValue" | "charValue" | "shortValue" | "byteValue") => |_, _, args| Ok(Value::I(args[0].i())),
        (_, "longValue") => |_, _, args| Ok(Value::J(args[0].j())),
        (_, "doubleValue") => |_, _, args| Ok(Value::D(args[0].d())),
        (_, "floatValue") => |_, _, args| Ok(Value::F(args[0].f())),
        ("java/lang/Integer", "max") => |_, _, args| Ok(Value::I(args[0].i().max(args[1].i()))),
        ("java/lang/Integer", "min") => |_, _, args| Ok(Value::I(args[0].i().min(args[1].i()))),
        ("java/lang/Integer", "compare") => |_, _, args| Ok(Value::I(args[0].i().cmp(&args[1].i()) as i32)),
        ("java/lang/Long", "compare") => |_, _, args| Ok(Value::I(args[0].j().cmp(&args[1].j()) as i32)),
        ("java/lang/Double", "compare") => |_, _, args| Ok(Value::I(java_compare(args[0].d(), args[1].d()))),
        ("java/lang/Integer", "toHexString") => |_, _, args| Ok(string(format!("{:x}", args[0].i() as u32))),
        ("java/lang/Integer", "toBinaryString") => |_, _, args| Ok(string(format!("{:b}", args[0].i() as u32))),
        ("java/lang/Double", "doubleToLongBits" | "doubleToRawLongBits") => |_, _, args| Ok(Value::J(args[0].d().to_bits() as i64)),
        ("java/lang/Double", "longBitsToDouble") => |_, _, args| Ok(Value::D(f64::from_bits(args[0].j() as u64))),
        ("java/lang/Float", "floatToIntBits" | "floatToRawIntBits") => |_, _, args| Ok(Value::I(args[0].f().to_bits() as i32)),
        ("java/lang/Float", "intBitsToFloat") => |_, _, args| Ok(Value::F(f32::from_bits(args[0].i() as u32))),
        ("java/lang/Double", "hashCode") if descriptor == "(D)I" => |_, _, args| {
            let bits = args[0].d().to_bits();
            Ok(Value::I((bits ^ (bits >> 32)) as i32))
        },
        ("java/lang/Double", "isInfinite") => |_, _, args| Ok(boolean(args[0].d().is_infinite())),
        ("java/lang/Float", "isInfinite") => |_, _, args| Ok(boolean(args[0].f().is_infinite())),
        ("java/lang/Float", "isFinite") => |_, _, args| Ok(boolean(args[0].f().is_finite())),
        ("java/lang/Float", "max") => |_, _, args| Ok(Value::F(java_max(f64::from(args[0].f()), f64::from(args[1].f())) as f32)),
        ("java/lang/Float", "min") => |_, _, args| Ok(Value::F(java_min(f64::from(args[0].f()), f64::from(args[1].f())) as f32)),
        ("java/lang/Double", "isFinite") => |_, _, args| Ok(boolean(args[0].d().is_finite())),
        ("java/lang/Float", "isNaN") => |_, _, args| Ok(boolean(args[0].f().is_nan())),
        ("java/lang/Integer", "numberOfLeadingZeros") => |_, _, args| Ok(Value::I(args[0].i().leading_zeros() as i32)),
        ("java/lang/Integer", "numberOfTrailingZeros") => |_, _, args| Ok(Value::I(args[0].i().trailing_zeros() as i32)),
        ("java/lang/Integer", "bitCount") => |_, _, args| Ok(Value::I(args[0].i().count_ones() as i32)),
        ("java/lang/Integer", "highestOneBit") => |_, _, args| Ok(Value::I(if args[0].i() == 0 { 0 } else { (1u32 << (31 - (args[0].i() as u32).leading_zeros())) as i32 })),
        ("java/lang/Integer", "rotateLeft") => |_, _, args| Ok(Value::I(args[0].i().rotate_left(args[1].i() as u32 & 31))),
        ("java/lang/Integer", "reverse") => |_, _, args| Ok(Value::I(args[0].i().reverse_bits())),
        ("java/lang/Integer", "parseUnsignedInt") => |rt, _, args| parse_int(rt, arg_str(args, 0), 10).map(Value::I),
        ("java/lang/Integer", "toUnsignedLong") => |_, _, args| Ok(Value::J(i64::from(args[0].i() as u32))),
        ("java/lang/Integer", "hashCode") if descriptor == "(I)I" => |_, _, args| Ok(Value::I(args[0].i())),
        ("java/lang/Long", "numberOfLeadingZeros") => |_, _, args| Ok(Value::I(args[0].j().leading_zeros() as i32)),
        ("java/lang/Long", "numberOfTrailingZeros") => |_, _, args| Ok(Value::I(args[0].j().trailing_zeros() as i32)),
        ("java/lang/Long", "bitCount") => |_, _, args| Ok(Value::I(args[0].j().count_ones() as i32)),
        ("java/lang/Long", "hashCode") if descriptor == "(J)I" => |_, _, args| Ok(Value::I((args[0].j() ^ (args[0].j() >> 32)) as i32)),
        ("java/lang/Long", "rotateLeft") => |_, _, args| Ok(Value::J(args[0].j().rotate_left(args[1].i() as u32 & 63))),
        ("java/lang/Long", "max") => |_, _, args| Ok(Value::J(args[0].j().max(args[1].j()))),
        ("java/lang/Long", "min") => |_, _, args| Ok(Value::J(args[0].j().min(args[1].j()))),
        ("java/lang/Long", "toHexString") => |_, _, args| Ok(string(format!("{:x}", args[0].j() as u64))),
        ("java/lang/Long", "signum") => |_, _, args| Ok(Value::I(args[0].j().signum() as i32)),
        ("java/lang/Boolean", "hashCode") if descriptor == "(Z)I" => |_, _, args| Ok(Value::I(if args[0].z() { 1231 } else { 1237 })),
        ("java/lang/Boolean", "logicalAnd") => |_, _, args| Ok(boolean(args[0].z() && args[1].z())),
        ("java/lang/Boolean", "logicalOr") => |_, _, args| Ok(boolean(args[0].z() || args[1].z())),
        ("java/lang/Double", "max") => |_, _, args| Ok(Value::D(java_max(args[0].d(), args[1].d()))),
        ("java/lang/Double", "min") => |_, _, args| Ok(Value::D(java_min(args[0].d(), args[1].d()))),
        ("java/lang/Character", "isLetterOrDigit") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(char::is_alphanumeric))),
        ("java/lang/Character", "isUpperCase") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(char::is_uppercase))),
        ("java/lang/Character", "isLowerCase") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(char::is_lowercase))),
        ("java/lang/Character", "isAlphabetic") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(char::is_alphabetic))),
        ("java/lang/Character", "digit") => |_, _, args| Ok(Value::I(char::from_u32(args[0].i() as u32).and_then(|c| c.to_digit(args[1].i() as u32)).map_or(-1, |digit| digit as i32))),
        ("java/lang/Character", "forDigit") => |_, _, args| Ok(Value::I(char::from_digit(args[0].i() as u32, args[1].i() as u32).map_or(0, |c| c as i32))),
        ("java/lang/Double", "isNaN") => |_, _, args| Ok(boolean(args[0].d().is_nan())),
        ("java/lang/Character", "isDigit") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| c.is_ascii_digit()))),
        ("java/lang/Character", "isLetter") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(char::is_alphabetic))),
        // Java's whitespace: Unicode spaces except the no-break ones, plus the ASCII controls it lists.
        ("java/lang/Character", "isWhitespace") => |_, _, args| Ok(boolean(java_whitespace(args[0].i()))),
        ("java/lang/Character", "isSpaceChar") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| c.is_whitespace() && !c.is_control()))),
        // Case mapping of one code point to one code point, as Character does (ß stays ß).
        ("java/lang/Character", "toUpperCase" | "toTitleCase") => |_, _, args| Ok(Value::I(single_case(args[0].i(), true))),
        ("java/lang/Character", "toLowerCase") => |_, _, args| Ok(Value::I(single_case(args[0].i(), false))),
        ("java/lang/Character", "isHighSurrogate") => |_, _, args| Ok(boolean((0xD800..0xDC00).contains(&args[0].i()))),
        ("java/lang/Character", "isLowSurrogate") => |_, _, args| Ok(boolean((0xDC00..0xE000).contains(&args[0].i()))),
        ("java/lang/Character", "isSurrogate") => |_, _, args| Ok(boolean((0xD800..0xE000).contains(&args[0].i()))),
        ("java/lang/Character", "isSurrogatePair") => |_, _, args| Ok(boolean((0xD800..0xDC00).contains(&args[0].i()) && (0xDC00..0xE000).contains(&args[1].i()))),
        ("java/lang/Character", "isBmpCodePoint") => |_, _, args| Ok(boolean((0..0x10000).contains(&args[0].i()))),
        ("java/lang/Character", "isValidCodePoint") => |_, _, args| Ok(boolean((0..=0x10FFFF).contains(&args[0].i()))),
        ("java/lang/Character", "highSurrogate") => |_, _, args| Ok(Value::I(((args[0].i() >> 10) + 0xD800 - (0x10000 >> 10)) & 0xFFFF)),
        ("java/lang/Character", "lowSurrogate") => |_, _, args| Ok(Value::I((args[0].i() & 0x3FF) + 0xDC00)),
        ("java/lang/Character", "isISOControl") => |_, _, args| Ok(boolean(matches!(args[0].i(), 0..=0x1F | 0x7F..=0x9F))),
        ("java/lang/Character", "isTitleCase") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| matches!(c, '\u{01C5}' | '\u{01C8}' | '\u{01CB}' | '\u{01F2}')))),
        ("java/lang/Character", "isJavaIdentifierStart" | "isUnicodeIdentifierStart") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$'))),
        ("java/lang/Character", "isJavaIdentifierPart" | "isUnicodeIdentifierPart") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$'))),
        ("java/lang/Character", "isIdeographic") => |_, _, args| Ok(boolean(matches!(args[0].i(), 0x3006 | 0x3007 | 0x3021..=0x3029 | 0x3038..=0x303A | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3134F))),
        ("java/lang/Character", "getNumericValue") => |_, _, args| Ok(Value::I(char::from_u32(args[0].i() as u32).and_then(|c| c.to_digit(36)).map_or(-1, |digit| digit as i32))),
        ("java/lang/Character", "isDefined") => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some())),
        ("java/lang/Character", "reverseBytes") => |_, _, args| Ok(Value::I(i32::from((args[0].i() as u16).swap_bytes()))),
        ("java/lang/Character", "compare") => |_, _, args| Ok(Value::I(args[0].i() - args[1].i())),
        ("java/lang/Character", "hashCode") if descriptor == "(C)I" => |_, _, args| Ok(Value::I(args[0].i())),
        ("java/lang/Character", "codePointAt") => |rt, descriptor, args| {
            // codePointAt(CharSequence or char[], index): a surrogate pair is one code point.
            let units: Vec<u16> = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Char(units)) => units.clone(),
                    Kind::Str(text) | Kind::Builder(text) => text.encode_utf16().collect(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let _ = descriptor;
            let index = check_index(rt, args[1].i(), units.len())?;
            let high = units[index];
            Ok(Value::I(match units.get(index + 1) {
                Some(&low) if (0xD800..0xDC00).contains(&high) && (0xDC00..0xE000).contains(&low) => ((i32::from(high) - 0xD800) << 10) + (i32::from(low) - 0xDC00) + 0x10000,
                _ => i32::from(high),
            }))
        },
        (_, "toString") => match descriptor {
            "()Ljava/lang/String;" => |rt, _, args| {
                let obj = receiver(rt, args)?;
                Ok(string(text_of(rt, &obj)))
            },
            _ => match descriptor.as_bytes()[1] {
                b'J' => |_, _, args| Ok(string(args[0].j().to_string())),
                b'D' => |rt, _, args| rt.stringify(b'D', &args[0]).map(string),
                b'F' => |rt, _, args| rt.stringify(b'F', &args[0]).map(string),
                b'Z' => |rt, _, args| rt.stringify(b'Z', &args[0]).map(string),
                b'C' => |rt, _, args| rt.stringify(b'C', &args[0]).map(string),
                _ => |_, _, args| Ok(string(args[0].i().to_string())),
            },
        },
        (_, "equals") => |rt, _, args| equals(rt, &args[0], &args[1]).map(boolean),
        (_, "hashCode") => |rt, _, args| hash_code(rt, &args[0]).map(Value::I),
        (_, "compareTo") => |_, _, args| Ok(Value::I(args[0].d().total_cmp(&args[1].d()) as i32)),
        _ => return None,
    };
    Some(native)
}

/// Java's `Math.max`/`min` for floating point: NaN wins, and -0.0 is below 0.0.
fn java_max(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left == 0.0 && right == 0.0 {
        if left.is_sign_negative() { right } else { left }
    } else {
        left.max(right)
    }
}

fn java_min(left: f64, right: f64) -> f64 {
    if left.is_nan() || right.is_nan() {
        f64::NAN
    } else if left == 0.0 && right == 0.0 {
        if left.is_sign_negative() { left } else { right }
    } else {
        left.min(right)
    }
}

/// `Double.compare`: -0.0 below 0.0, every NaN equal to every other and above everything else.
fn java_compare(left: f64, right: f64) -> i32 {
    match (left.is_nan(), right.is_nan()) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => -1,
        _ => left.total_cmp(&right) as i32,
    }
}

/// `Math.round`: floor(x + 1/2) computed exactly, saturating, NaN to 0.
fn java_round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

fn overflow(rt: &Rt<'_>, kind: &str) -> crate::Thrown {
    rt.throwable("java/lang/ArithmeticException", Some(format!("{kind} overflow")))
}

fn math_method(name: &str, descriptor: &str) -> Option<Native> {
    let kind = descriptor.as_bytes().get(1).copied().unwrap_or(b'D');
    let native: Native = match (name, kind) {
        ("random", _) => |rt, _, _| Ok(Value::D(rt.next_random())),
        ("max", b'I') => |_, _, args| Ok(Value::I(args[0].i().max(args[1].i()))),
        ("max", b'J') => |_, _, args| Ok(Value::J(args[0].j().max(args[1].j()))),
        ("max", b'F') => |_, _, args| Ok(Value::F(java_max(f64::from(args[0].f()), f64::from(args[1].f())) as f32)),
        ("max", _) => |_, _, args| Ok(Value::D(java_max(args[0].d(), args[1].d()))),
        ("min", b'I') => |_, _, args| Ok(Value::I(args[0].i().min(args[1].i()))),
        ("min", b'J') => |_, _, args| Ok(Value::J(args[0].j().min(args[1].j()))),
        ("min", b'F') => |_, _, args| Ok(Value::F(java_min(f64::from(args[0].f()), f64::from(args[1].f())) as f32)),
        ("min", _) => |_, _, args| Ok(Value::D(java_min(args[0].d(), args[1].d()))),
        ("abs", b'I') => |_, _, args| Ok(Value::I(args[0].i().wrapping_abs())),
        ("abs", b'J') => |_, _, args| Ok(Value::J(args[0].j().wrapping_abs())),
        ("abs", b'F') => |_, _, args| Ok(Value::F(args[0].f().abs())),
        ("abs", _) => |_, _, args| Ok(Value::D(args[0].d().abs())),
        ("absExact", b'I') => |rt, _, args| args[0].i().checked_abs().map(Value::I).ok_or_else(|| rt.throwable("java/lang/ArithmeticException", Some("Overflow to represent absolute value of Integer.MIN_VALUE".to_owned()))),
        ("absExact", _) => |rt, _, args| args[0].j().checked_abs().map(Value::J).ok_or_else(|| rt.throwable("java/lang/ArithmeticException", Some("Overflow to represent absolute value of Long.MIN_VALUE".to_owned()))),
        ("floor", _) => |_, _, args| Ok(Value::D(args[0].d().floor())),
        ("ceil", _) => |_, _, args| Ok(Value::D(args[0].d().ceil())),
        ("rint", _) => |_, _, args| Ok(Value::D(args[0].d().round_ties_even())),
        ("round", b'F') => |_, _, args| Ok(Value::I(java_round(f64::from(args[0].f())) as i32)),
        ("round", _) => |_, _, args| Ok(Value::J(java_round(args[0].d()) as i64)),
        ("sqrt", _) => |_, _, args| Ok(Value::D(args[0].d().sqrt())),
        ("cbrt", _) => |_, _, args| Ok(Value::D(args[0].d().cbrt())),
        ("pow", _) => |_, _, args| Ok(Value::D(args[0].d().powf(args[1].d()))),
        ("exp", _) => |_, _, args| Ok(Value::D(args[0].d().exp())),
        ("expm1", _) => |_, _, args| Ok(Value::D(args[0].d().exp_m1())),
        ("log", _) => |_, _, args| Ok(Value::D(args[0].d().ln())),
        ("log10", _) => |_, _, args| Ok(Value::D(args[0].d().log10())),
        ("log1p", _) => |_, _, args| Ok(Value::D(args[0].d().ln_1p())),
        ("sin", _) => |_, _, args| Ok(Value::D(args[0].d().sin())),
        ("cos", _) => |_, _, args| Ok(Value::D(args[0].d().cos())),
        ("tan", _) => |_, _, args| Ok(Value::D(args[0].d().tan())),
        ("asin", _) => |_, _, args| Ok(Value::D(args[0].d().asin())),
        ("acos", _) => |_, _, args| Ok(Value::D(args[0].d().acos())),
        ("atan", _) => |_, _, args| Ok(Value::D(args[0].d().atan())),
        ("atan2", _) => |_, _, args| Ok(Value::D(args[0].d().atan2(args[1].d()))),
        ("sinh", _) => |_, _, args| Ok(Value::D(args[0].d().sinh())),
        ("cosh", _) => |_, _, args| Ok(Value::D(args[0].d().cosh())),
        ("tanh", _) => |_, _, args| Ok(Value::D(args[0].d().tanh())),
        ("hypot", _) => |_, _, args| Ok(Value::D(args[0].d().hypot(args[1].d()))),
        ("toRadians", _) => |_, _, args| Ok(Value::D(args[0].d() * 0.017453292519943295)),
        ("toDegrees", _) => |_, _, args| Ok(Value::D(args[0].d() * 57.29577951308232)),
        ("signum", b'F') => |_, _, args| {
            let value = args[0].f();
            Ok(Value::F(if value == 0.0 || value.is_nan() { value } else { value.signum() }))
        },
        ("signum", _) => |_, _, args| {
            let value = args[0].d();
            Ok(Value::D(if value == 0.0 || value.is_nan() { value } else { value.signum() }))
        },
        ("copySign", b'F') => |_, _, args| Ok(Value::F(args[0].f().copysign(args[1].f()))),
        ("copySign", _) => |_, _, args| Ok(Value::D(args[0].d().copysign(args[1].d()))),
        ("ulp", b'F') => |_, _, args| {
            let value = args[0].f().abs();
            Ok(Value::F(if value.is_finite() { f32::from_bits(value.to_bits() + 1) - value } else { value }))
        },
        ("ulp", _) => |_, _, args| {
            let value = args[0].d().abs();
            Ok(Value::D(if value.is_finite() { f64::from_bits(value.to_bits() + 1) - value } else { value }))
        },
        ("nextUp", b'F') => |_, _, args| Ok(Value::F(args[0].f().next_up())),
        ("nextUp", _) => |_, _, args| Ok(Value::D(args[0].d().next_up())),
        ("nextDown", b'F') => |_, _, args| Ok(Value::F(args[0].f().next_down())),
        ("nextDown", _) => |_, _, args| Ok(Value::D(args[0].d().next_down())),
        ("fma", b'F') => |_, _, args| Ok(Value::F(args[0].f().mul_add(args[1].f(), args[2].f()))),
        ("fma", _) => |_, _, args| Ok(Value::D(args[0].d().mul_add(args[1].d(), args[2].d()))),
        ("floorDiv", b'I') => |rt, _, args| {
            let (left, right) = (args[0].i(), args[1].i());
            let quotient = rt.idiv(left, right)?;
            Ok(Value::I(if (left % right != 0) && ((left < 0) != (right < 0)) { quotient - 1 } else { quotient }))
        },
        ("floorDiv", _) => |rt, descriptor, args| {
            let left = args[0].j();
            let right = if descriptor.starts_with("(JI)") { i64::from(args[1].i()) } else { args[1].j() };
            if right == 0 {
                return Err(rt.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
            }
            let quotient = left.wrapping_div(right);
            Ok(Value::J(if left.wrapping_rem(right) != 0 && ((left < 0) != (right < 0)) { quotient - 1 } else { quotient }))
        },
        ("floorMod", b'I') => |rt, _, args| {
            let (left, right) = (args[0].i(), args[1].i());
            let remainder = rt.irem(left, right)?;
            Ok(Value::I(if remainder != 0 && ((remainder < 0) != (right < 0)) { remainder + right } else { remainder }))
        },
        ("floorMod", _) => |rt, descriptor, args| {
            let left = args[0].j();
            let int_divisor = descriptor.starts_with("(JI)");
            let right = if int_divisor { i64::from(args[1].i()) } else { args[1].j() };
            if right == 0 {
                return Err(rt.throwable("java/lang/ArithmeticException", Some("/ by zero".to_owned())));
            }
            let remainder = left.wrapping_rem(right);
            let modulus = if remainder != 0 && ((remainder < 0) != (right < 0)) { remainder + right } else { remainder };
            Ok(if int_divisor { Value::I(modulus as i32) } else { Value::J(modulus) })
        },
        ("ceilDiv", b'I') => |rt, _, args| {
            let (left, right) = (args[0].i(), args[1].i());
            let quotient = rt.idiv(left, right)?;
            Ok(Value::I(if (left % right != 0) && ((left < 0) == (right < 0)) { quotient + 1 } else { quotient }))
        },
        ("addExact", b'I') => |rt, _, args| args[0].i().checked_add(args[1].i()).map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("addExact", _) => |rt, _, args| args[0].j().checked_add(args[1].j()).map(Value::J).ok_or_else(|| overflow(rt, "long")),
        ("subtractExact", b'I') => |rt, _, args| args[0].i().checked_sub(args[1].i()).map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("subtractExact", _) => |rt, _, args| args[0].j().checked_sub(args[1].j()).map(Value::J).ok_or_else(|| overflow(rt, "long")),
        ("multiplyExact", b'I') => |rt, _, args| args[0].i().checked_mul(args[1].i()).map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("multiplyExact", _) => |rt, descriptor, args| {
            let right = if descriptor.starts_with("(JI)") { i64::from(args[1].i()) } else { args[1].j() };
            args[0].j().checked_mul(right).map(Value::J).ok_or_else(|| overflow(rt, "long"))
        },
        ("incrementExact", b'I') => |rt, _, args| args[0].i().checked_add(1).map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("incrementExact", _) => |rt, _, args| args[0].j().checked_add(1).map(Value::J).ok_or_else(|| overflow(rt, "long")),
        ("decrementExact", b'I') => |rt, _, args| args[0].i().checked_sub(1).map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("decrementExact", _) => |rt, _, args| args[0].j().checked_sub(1).map(Value::J).ok_or_else(|| overflow(rt, "long")),
        ("negateExact", b'I') => |rt, _, args| args[0].i().checked_neg().map(Value::I).ok_or_else(|| overflow(rt, "integer")),
        ("negateExact", _) => |rt, _, args| args[0].j().checked_neg().map(Value::J).ok_or_else(|| overflow(rt, "long")),
        ("toIntExact", _) => |rt, _, args| i32::try_from(args[0].j()).map(Value::I).map_err(|_| overflow(rt, "integer")),
        ("multiplyHigh", _) => |_, _, args| Ok(Value::J(((i128::from(args[0].j()) * i128::from(args[1].j())) >> 64) as i64)),
        ("multiplyFull", _) => |_, _, args| Ok(Value::J(i64::from(args[0].i()) * i64::from(args[1].i()))),
        ("clamp", b'J') if descriptor.ends_with(")I") => |_, _, args| Ok(Value::I(args[0].j().clamp(i64::from(args[1].i()), i64::from(args[2].i())) as i32)),
        ("clamp", b'J') => |_, _, args| Ok(Value::J(args[0].j().clamp(args[1].j(), args[2].j()))),
        ("clamp", b'F') => |_, _, args| Ok(Value::F(args[0].f().clamp(args[1].f(), args[2].f()))),
        ("clamp", b'D') => |_, _, args| Ok(Value::D(args[0].d().clamp(args[1].d(), args[2].d()))),
        _ => return None,
    };
    Some(native)
}

fn objects_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "equals" => |rt, _, args| equals(rt, &args[0], &args[1]).map(boolean),
        "hash" => |rt, _, args| {
            let mut hash = 1i32;
            for value in varargs(args, 0) {
                hash = hash.wrapping_mul(31).wrapping_add(hash_code(rt, &value)?);
            }
            Ok(Value::I(hash))
        },
        "hashCode" => |rt, _, args| hash_code(rt, &args[0]).map(Value::I),
        "isNull" => |_, _, args| Ok(boolean(args[0].is_null())),
        "nonNull" => |_, _, args| Ok(boolean(!args[0].is_null())),
        "toString" => |rt, _, args| rt.stringify(b'L', &args[0]).map(string),
        "requireNonNull" if descriptor.starts_with("(Ljava/lang/Object;Ljava/lang/String;)") => |rt, _, args| {
            if args[0].is_null() {
                return Err(rt.throwable("java/lang/NullPointerException", arg_str(args, 1)));
            }
            Ok(args[0].clone())
        },
        "requireNonNull" => |rt, _, args| {
            if args[0].is_null() {
                return Err(rt.null_pointer());
            }
            Ok(args[0].clone())
        },
        "checkIndex" => |rt, _, args| {
            let (index, length) = (args[0].i(), args[1].i());
            if index < 0 || index >= length {
                return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("Index {index} out of bounds for length {length}"))));
            }
            Ok(Value::I(index))
        },
        "checkFromToIndex" => |rt, _, args| {
            let (from, to, length) = (args[0].i(), args[1].i(), args[2].i());
            if from < 0 || from > to || to > length {
                return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("Range [{from}, {to}) out of bounds for length {length}"))));
            }
            Ok(Value::I(from))
        },
        "requireNonNullElseGet" => |rt, _, args| {
            if !args[0].is_null() {
                return Ok(args[0].clone());
            }
            let supplier = args[1].r().ok_or_else(|| rt.null_pointer())?;
            rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])
        },
        "compare" => |rt, _, args| {
            if args[0].r().zip(args[1].r()).is_some_and(|(left, right)| left.same(&right)) || (args[0].is_null() && args[1].is_null()) {
                return Ok(Value::I(0));
            }
            let comparator = args[2].r().ok_or_else(|| rt.null_pointer())?;
            rt.call_functional(&comparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &args[..2])
        },
        "requireNonNullElse" => |_, _, args| Ok(if args[0].is_null() { args[1].clone() } else { args[0].clone() }),
        _ => return None,
    };
    Some(native)
}

fn uuid_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "toString" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(string(text_of(rt, &obj)))
        },
        "fromString" => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            parse_uuid(&text)
                .map(|id| Value::of(Obj::new(Kind::Uuid(id))))
                .ok_or_else(|| rt.throwable("java/lang/IllegalArgumentException", Some(format!("Invalid UUID string: {text}"))))
        },
        "randomUUID" => |rt, _, _| {
            let high = (rt.next_random() * 2f64.powi(52)) as u128;
            let low = (rt.next_random() * 2f64.powi(52)) as u128;
            let id = (high << 76 | low << 12) & !(0xF << 76) | (4 << 76);
            Ok(Value::of(Obj::new(Kind::Uuid(id & !(0x3 << 62) | (0x2 << 62)))))
        },
        "equals" => |rt, _, args| equals(rt, &args[0], &args[1]).map(boolean),
        "hashCode" => |rt, _, args| hash_code(rt, &args[0]).map(Value::I),
        "compareTo" => |_, _, args| {
            // Most significant halves first, then least, each as a signed long, as UUID.compareTo does.
            let id = |value: &Value| match value.r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Uuid(id) => ((*id >> 64) as u64 as i64, *id as u64 as i64),
                    _ => (0, 0),
                },
                None => (0, 0),
            };
            Ok(Value::I(id(&args[0]).cmp(&id(&args[1])) as i32))
        },
        "<init>" => |rt, _, args| {
            let id = (u128::from(args[1].j() as u64) << 64) | u128::from(args[2].j() as u64);
            let target = args[0].r().ok_or_else(|| rt.null_pointer())?;
            target.replace(Kind::Uuid(id));
            Ok(Value::Void)
        },
        "getMostSignificantBits" => |rt, _, args| Ok(Value::J((uuid_of(rt, args)? >> 64) as u64 as i64)),
        "getLeastSignificantBits" => |rt, _, args| Ok(Value::J(uuid_of(rt, args)? as u64 as i64)),
        "version" => |rt, _, args| Ok(Value::I(((uuid_of(rt, args)? >> 76) & 0xF) as i32)),
        "variant" => |rt, _, args| {
            // (least >>> (64 - (least >>> 62))) & (least >> 63), with Java's shift counts taken mod 64.
            let least = uuid_of(rt, args)? as u64 as i64;
            let shift = 64 - ((least as u64) >> 62) as u32;
            Ok(Value::I((((least as u64).wrapping_shr(shift)) & ((least >> 63) as u64)) as i32))
        },
        "nameUUIDFromBytes" => |rt, _, args| {
            // Version 3: the MD5 of the bytes, with the version and variant bits set.
            let bytes: Vec<u8> = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(Array::Byte(bytes)) => bytes.iter().map(|byte| *byte as u8).collect(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let mut digest = crate::jdk::md5(&bytes);
            digest[6] = (digest[6] & 0x0f) | 0x30;
            digest[8] = (digest[8] & 0x3f) | 0x80;
            Ok(Value::of(Obj::new(Kind::Uuid(u128::from_be_bytes(digest)))))
        },
        _ => return None,
    };
    Some(native)
}

fn optional_inner(rt: &Rt<'_>, args: &[Value]) -> JResult<Ref> {
    let obj = receiver(rt, args)?;
    let inner = match &*obj.borrow() {
        Kind::Optional(inner) => inner.clone(),
        _ => None,
    };
    Ok(inner)
}

fn optional_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "of" | "ofNullable" => |_, _, args| Ok(Value::of(Obj::new(Kind::Optional(args[0].r())))),
        "empty" => |_, _, _| Ok(Value::of(Obj::new(Kind::Optional(None)))),
        "isPresent" => |rt, _, args| Ok(boolean(optional_inner(rt, args)?.is_some())),
        "isEmpty" => |rt, _, args| Ok(boolean(optional_inner(rt, args)?.is_none())),
        "get" | "getAsInt" | "getAsLong" | "getAsDouble" => |rt, _, args| optional_inner(rt, args)?.map(Value::of).ok_or_else(|| rt.throwable("java/util/NoSuchElementException", Some("No value present".to_owned()))),
        "orElseThrow" => |rt, _, args| match optional_inner(rt, args)? {
            Some(value) => Ok(Value::of(value)),
            None => match args.get(1).and_then(Value::r) {
                Some(supplier) => {
                    let thrown = rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?;
                    Err(rt.throw_ref(thrown.r()))
                }
                None => Err(rt.throwable("java/util/NoSuchElementException", Some("No value present".to_owned()))),
            },
        },
        "orElseGet" => |rt, _, args| match optional_inner(rt, args)? {
            Some(value) => Ok(Value::of(value)),
            None => {
                let supplier = args[1].r().ok_or_else(|| rt.null_pointer())?;
                rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])
            }
        },
        "filter" => |rt, _, args| {
            let kept = match (optional_inner(rt, args)?, args[1].r()) {
                (Some(inner), Some(predicate)) => rt.call_functional(&predicate, "test", "(Ljava/lang/Object;)Z", &[Value::of(inner.clone())])?.z().then_some(inner),
                _ => None,
            };
            Ok(Value::of(Obj::new(Kind::Optional(kept))))
        },
        "flatMap" => |rt, _, args| match (optional_inner(rt, args)?, args[1].r()) {
            (Some(inner), Some(function)) => rt.call_functional(&function, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::of(inner)]),
            _ => Ok(Value::of(Obj::new(Kind::Optional(None)))),
        },
        "ifPresentOrElse" => |rt, _, args| {
            match optional_inner(rt, args)? {
                Some(inner) => {
                    let callback = args[1].r().ok_or_else(|| rt.null_pointer())?;
                    rt.call_functional(&callback, "accept", "(Ljava/lang/Object;)V", &[Value::of(inner)])?;
                }
                None => {
                    let callback = args[2].r().ok_or_else(|| rt.null_pointer())?;
                    rt.call_functional(&callback, "run", "()V", &[])?;
                }
            }
            Ok(Value::Void)
        },
        "equals" => |rt, _, args| equals(rt, &args[0], &args[1]).map(boolean),
        "orElse" => |rt, _, args| Ok(optional_inner(rt, args)?.map_or_else(|| args[1].clone(), Value::of)),
        "ifPresent" => |rt, _, args| {
            if let (Some(inner), Some(callback)) = (optional_inner(rt, args)?, args[1].r()) {
                rt.call_functional(&callback, "accept", "(Ljava/lang/Object;)V", &[Value::of(inner)])?;
            }
            Ok(Value::Void)
        },
        "map" => |rt, _, args| {
            let mapped = match (optional_inner(rt, args)?, args[1].r()) {
                (Some(inner), Some(callback)) => rt.call_functional(&callback, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[Value::of(inner)])?.r(),
                _ => None,
            };
            Ok(Value::of(Obj::new(Kind::Optional(mapped))))
        },
        _ => return None,
    };
    Some(native)
}

fn random_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", _) => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Random(0));
            }
            Ok(Value::Void)
        },
        ("current", _) => |_, _, _| Ok(Value::of(Obj::new(Kind::Random(0)))),
        ("nextInt", "()I") => |rt, _, _| Ok(Value::I((rt.next_random() * 4_294_967_296.0) as i64 as i32)),
        ("nextInt", "(I)I") => |rt, _, args| {
            let bound = args[1].i();
            if bound <= 0 {
                return Err(rt.throwable("java/lang/IllegalArgumentException", Some("bound must be positive".to_owned())));
            }
            Ok(Value::I((rt.next_random() * f64::from(bound)) as i32))
        },
        ("nextInt", "(II)I") => |rt, _, args| {
            let (low, high) = (args[1].i(), args[2].i());
            Ok(Value::I(low + (rt.next_random() * f64::from(high - low)) as i32))
        },
        ("nextDouble", _) => |rt, _, _| Ok(Value::D(rt.next_random())),
        ("nextFloat", _) => |rt, _, _| Ok(Value::F(rt.next_random() as f32)),
        ("nextBoolean", _) => |rt, _, _| Ok(boolean(rt.next_random() < 0.5)),
        ("nextLong", _) => |rt, _, _| Ok(Value::J((rt.next_random() * 9.2e18) as i64)),
        _ => return None,
    };
    Some(native)
}

#[allow(clippy::too_many_lines)]
/// The table a hash collection's constructor asks for.
fn requested_capacity(rt: &mut Rt<'_>, descriptor: &str, args: &[Value]) -> JResult<usize> {
    Ok(match descriptor {
        "(I)V" | "(IF)V" | "(IFI)V" => args[1].i().max(0) as usize,
        "()V" => 16,
        // A copy: room for the source's elements.
        _ => {
            let size = match args[1].r() {
                Some(source) => match &*source.borrow() {
                    Kind::Map(entries) => Some(entries.len()),
                    Kind::List(items) | Kind::Set(items) => Some(items.len()),
                    _ => None,
                },
                None => None,
            };
            let size = match size {
                Some(size) => size,
                None => crate::inherit::elements(rt, &args[1]).map(|items| items.len()).unwrap_or(0),
            };
            crate::order::capacity_for(size)
        }
    })
}

/// The comparator a tree collection's constructor was given, or the one of the sorted collection it copies.
fn requested_comparator(rt: &mut Rt<'_>, descriptor: &str, args: &[Value]) -> Option<Obj> {
    if descriptor == "(Ljava/util/Comparator;)V" {
        return args[1].r();
    }
    let _ = rt;
    None
}

fn hash_map_init(rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let capacity = requested_capacity(rt, descriptor, args)?;
    let init = map_method("<init>", descriptor).expect("maps have constructors");
    init(rt, descriptor, args)?;
    if let Some(obj) = args[0].r() {
        crate::order::hash_table(rt, &obj, capacity);
    }
    Ok(Value::Void)
}

fn tree_map_init(rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let comparator = requested_comparator(rt, descriptor, args);
    let init = map_method("<init>", descriptor).expect("maps have constructors");
    init(rt, descriptor, args)?;
    if let Some(obj) = args[0].r() {
        crate::order::tree(rt, &obj, comparator);
    }
    Ok(Value::Void)
}

fn hash_set_init(rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let capacity = requested_capacity(rt, descriptor, args)?;
    let init = collection_method("java/util/HashSet", "<init>", descriptor).expect("sets have constructors");
    init(rt, descriptor, args)?;
    if let Some(obj) = args[0].r() {
        crate::order::hash_table(rt, &obj, capacity);
    }
    Ok(Value::Void)
}

fn tree_set_init(rt: &mut Rt<'_>, descriptor: &'static str, args: &[Value]) -> JResult<Value> {
    let comparator = requested_comparator(rt, descriptor, args);
    let init = collection_method("java/util/TreeSet", "<init>", descriptor).expect("sets have constructors");
    init(rt, descriptor, args)?;
    if let Some(obj) = args[0].r() {
        crate::order::tree(rt, &obj, comparator);
    }
    Ok(Value::Void)
}

fn map_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("<init>", "(Ljava/util/Map;)V" | "(Ljava/util/SortedMap;)V") => |rt, _, args| {
            let entries = crate::inherit::entries(rt, &args[1])?;
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Map(JMap::new()));
            }
            for (key, value) in entries {
                map_put(rt, args, &key, &value, false)?;
            }
            Ok(Value::Void)
        },
        ("<init>", _) => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Map(JMap::new()));
            }
            Ok(Value::Void)
        },
        ("putAll", _) => |rt, _, args| {
            for (key, value) in crate::inherit::entries(rt, &args[1])? {
                map_put(rt, args, &key, &value, false)?;
            }
            Ok(Value::Void)
        },
        ("of", _) => |_, _, args| {
            let entries = args.chunks(2).filter(|pair| pair.len() == 2).map(|pair| (pair[0].clone(), pair[1].clone())).collect::<Vec<_>>();
            Ok(Value::of(Obj::new(Kind::Map(entries.into()))))
        },
        ("ofEntries", _) => |rt, _, args| {
            let entries = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(array) => array.values(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let mut pairs = Vec::new();
            for entry in entries {
                let key = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", std::slice::from_ref(&entry))?;
                let value = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &[entry])?;
                pairs.push((key, value));
            }
            Ok(Value::of(Obj::new(Kind::Map(pairs.into()))))
        },
        ("entry", _) => |_, _, args| Ok(Value::of(Obj::new(Kind::Entry { key: args[0].clone(), value: args[1].clone(), map: None }))),
        ("copyOf", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Map(crate::inherit::entries(rt, &args[0])?.into())))),
        ("get", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let at = find_key(rt, &obj, &args[1])?;
            Ok(map_value_at(&obj, at).unwrap_or_else(Value::null))
        },
        ("getOrDefault", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let at = find_key(rt, &obj, &args[1])?;
            Ok(map_value_at(&obj, at).unwrap_or_else(|| args[2].clone()))
        },
        ("containsKey", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            Ok(boolean(find_key(rt, &obj, &args[1])?.is_some()))
        },
        ("containsValue", _) => |rt, _, args| {
            let (_, entries) = map_entries(rt, args)?;
            for (_, value) in &entries {
                if equals(rt, value, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        ("put", _) => |rt, _, args| map_put(rt, args, &args[1], &args[2], false),
        ("replace", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;") => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let Some(at) = find_key(rt, &obj, &args[1])? else { return Ok(Value::null()) };
            let previous = match &mut *obj.borrow_mut() {
                Kind::Map(entries) => entries.get_mut(at).map(|entry| std::mem::replace(&mut entry.1, args[2].clone())),
                _ => None,
            };
            Ok(previous.unwrap_or_else(Value::null))
        },
        ("replace", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let Some(at) = find_key(rt, &obj, &args[1])? else { return Ok(boolean(false)) };
            let Some(current) = map_value_at(&obj, Some(at)) else { return Ok(boolean(false)) };
            if !equals(rt, &current, &args[2])? {
                return Ok(boolean(false));
            }
            if let Kind::Map(entries) = &mut *obj.borrow_mut()
                && let Some(entry) = entries.get_mut(at)
            {
                entry.1 = args[3].clone();
            }
            Ok(boolean(true))
        },
        ("replaceAll", _) => |rt, _, args| {
            let (obj, entries) = map_entries(rt, args)?;
            let function = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let mut replaced = Vec::with_capacity(entries.len());
            for (key, value) in entries {
                let value = rt.call_functional(&function, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[key.clone(), value])?;
                replaced.push((key, value));
            }
            obj.replace(Kind::Map(replaced.into()));
            Ok(Value::Void)
        },
        ("putIfAbsent", _) => |rt, _, args| map_put(rt, args, &args[1], &args[2], true),
        ("remove", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let at = find_key(rt, &obj, &args[1])?;
            let removed = match (&mut *obj.borrow_mut(), at) {
                (Kind::Map(entries), Some(at)) if at < entries.len() => entries.remove(at).1,
                _ => Value::null(),
            };
            Ok(removed)
        },
        ("size", _) => |rt, _, args| Ok(Value::I(map_len(rt, args)? as i32)),
        ("isEmpty", _) => |rt, _, args| Ok(boolean(map_len(rt, args)? == 0)),
        ("clear", _) => |rt, _, args| {
            let obj = receiver(rt, args)?;
            obj.replace(Kind::Map(JMap::new()));
            Ok(Value::Void)
        },
        ("keySet" | "navigableKeySet", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::MapView(map_entries(rt, args)?.0, b'K')))),
        ("values", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::MapView(map_entries(rt, args)?.0, b'V')))),
        ("entrySet", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::MapView(map_entries(rt, args)?.0, b'E')))),
        ("merge", _) => |rt, _, args| {
            let (obj, entries) = map_entries(rt, args)?;
            let merged = match find_entry(rt, &entries, &args[1])? {
                Some(at) if !entries[at].1.is_null() => {
                    let old = entries[at].1.clone();
                    let callback = args[3].r().ok_or_else(|| rt.null_pointer())?;
                    rt.call_functional(&callback, "apply", "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;", &[old, args[2].clone()])?
                }
                _ => args[2].clone(),
            };
            let (_, mut entries) = map_entries(rt, args)?;
            match find_entry(rt, &entries, &args[1])? {
                Some(at) if merged.is_null() => {
                    entries.remove(at);
                }
                Some(at) => entries[at].1 = merged.clone(),
                None if merged.is_null() => {}
                None => entries.push((args[1].clone(), merged.clone())),
            }
            obj.replace(Kind::Map(entries.into()));
            Ok(merged)
        },
        ("computeIfAbsent", _) => |rt, _, args| {
            let obj = map_receiver(rt, args)?;
            let at = find_key(rt, &obj, &args[1])?;
            if let Some(present) = map_value_at(&obj, at)
                && !present.is_null()
            {
                return Ok(present);
            }
            let callback = args[2].r().ok_or_else(|| rt.null_pointer())?;
            let computed = rt.call_functional(&callback, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[args[1].clone()])?;
            if !computed.is_null() {
                map_put(rt, args, &args[1], &computed, false)?;
            }
            Ok(computed)
        },
        ("forEach", _) => |rt, _, args| {
            let (obj, entries) = map_entries(rt, args)?;
            let entries = crate::order::entries(rt, &obj, entries)?;
            let callback = args[1].r().ok_or_else(|| rt.null_pointer())?;
            for (key, value) in entries {
                rt.call_functional(&callback, "accept", "(Ljava/lang/Object;Ljava/lang/Object;)V", &[key, value])?;
            }
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}


fn map_receiver(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    let obj = receiver(rt, args)?;
    if !matches!(&*obj.borrow(), Kind::Map(_)) {
        return Err(rt.unsupported("this kind of map"));
    }
    Ok(obj)
}

fn map_len(rt: &Rt<'_>, args: &[Value]) -> JResult<usize> {
    let obj = map_receiver(rt, args)?;
    let len = match &*obj.borrow() {
        Kind::Map(entries) => entries.len(),
        _ => 0,
    };
    Ok(len)
}

fn map_put(rt: &mut Rt<'_>, args: &[Value], key: &Value, value: &Value, only_if_absent: bool) -> JResult<Value> {
    let obj = map_receiver(rt, args)?;
    let at = find_key(rt, &obj, key)?;
    if let Some(at) = at {
        let previous = map_value_at(&obj, Some(at)).unwrap_or_else(Value::null);
        if (!only_if_absent || previous.is_null())
            && let Kind::Map(entries) = &mut *obj.borrow_mut()
        {
            entries.set_value(at, value.clone());
        }
        return Ok(previous);
    }
    // A new key: added to the index too, when the map has one.
    let indexed = matches!(&*obj.borrow(), Kind::Map(entries) if entries.index().is_some());
    let hash = if indexed { Some(hash_code(rt, key)?) } else { None };
    if let Kind::Map(entries) = &mut *obj.borrow_mut() {
        entries.push_hashed(hash, key.clone(), value.clone());
    }
    Ok(Value::null())
}

fn entry_parts(rt: &Rt<'_>, args: &[Value]) -> JResult<(Value, Value)> {
    let obj = receiver(rt, args)?;
    let parts = match &*obj.borrow() {
        Kind::Entry { key, value, .. } => (key.clone(), value.clone()),
        Kind::List(pair) if pair.len() == 2 => (pair[0].clone(), pair[1].clone()),
        _ => return Err(rt.throwable("java/lang/ClassCastException", Some("not a map entry".to_owned()))),
    };
    Ok(parts)
}

fn entry_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "<init>" => |rt, descriptor, args| {
            // `new SimpleEntry(key, value)` or `new SimpleEntry(entry)`.
            let (key, value) = if descriptor.starts_with("(Ljava/util/Map$Entry;)") {
                let key = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &args[1..2])?;
                let value = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &args[1..2])?;
                (key, value)
            } else {
                (args[1].clone(), args.get(2).cloned().unwrap_or_else(Value::null))
            };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Entry { key, value, map: None });
            }
            Ok(Value::Void)
        },
        "setValue" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let (key, previous, map) = match &mut *obj.borrow_mut() {
                Kind::Entry { key, value, map } => {
                    let previous = std::mem::replace(value, args[1].clone());
                    (key.clone(), previous, map.clone())
                }
                _ => return Err(rt.throwable("java/lang/UnsupportedOperationException", None)),
            };
            // An entry of a map's entrySet writes through to the map.
            if let Some(map) = map
                && let Kind::Map(entries) = &mut *map.borrow_mut()
                && let Some(entry) = entries.iter_mut().find(|(candidate, _)| same(candidate, &key))
            {
                entry.1 = args[1].clone();
            }
            Ok(previous)
        },
        "toString" => |rt, _, args| {
            let (key, value) = entry_parts(rt, args)?;
            let key = rt.stringify(b'L', &key)?;
            let value = rt.stringify(b'L', &value)?;
            Ok(string(format!("{key}={value}")))
        },
        "equals" => |rt, _, args| {
            let (key, value) = entry_parts(rt, args)?;
            let Some(other) = args[1].r() else { return Ok(boolean(false)) };
            if !rt.instance_of(&Some(other), "java/util/Map$Entry") {
                return Ok(boolean(false));
            }
            let other_key = rt.invoke(Call::Interface, "java/util/Map$Entry", "getKey", "()Ljava/lang/Object;", &args[1..2])?;
            let other_value = rt.invoke(Call::Interface, "java/util/Map$Entry", "getValue", "()Ljava/lang/Object;", &args[1..2])?;
            Ok(boolean(equals(rt, &key, &other_key)? && equals(rt, &value, &other_value)?))
        },
        "hashCode" => |rt, _, args| {
            let (key, value) = entry_parts(rt, args)?;
            Ok(Value::I(hash_code(rt, &key)? ^ hash_code(rt, &value)?))
        },
        "getKey" => |rt, _, args| Ok(entry_parts(rt, args)?.0),
        "getValue" => |rt, _, args| Ok(entry_parts(rt, args)?.1),
        _ => return None,
    };
    Some(native)
}

#[allow(clippy::too_many_lines)]
/// `Stack` and `Vector`: a list whose top is its end.
fn stack_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("push", _) | ("addElement", _) => |rt, descriptor, args| {
            let (obj, mut items) = list_items(rt, args)?;
            items.push(args[1].clone());
            set_items(&obj, items);
            Ok(if descriptor.ends_with(")V") { Value::Void } else { args[1].clone() })
        },
        ("pop", _) => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            let top = items.pop().ok_or_else(|| rt.throwable("java/util/EmptyStackException", None))?;
            set_items(&obj, items);
            Ok(top)
        },
        ("peek" | "lastElement", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            items.last().cloned().ok_or_else(|| rt.throwable("java/util/EmptyStackException", None))
        },
        ("firstElement", _) => |rt, _, args| list_items(rt, args)?.1.first().cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None)),
        ("elementAt", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            let at = check_index(rt, args[1].i(), items.len())?;
            Ok(items[at].clone())
        },
        ("empty", _) => |rt, _, args| Ok(boolean(list_items(rt, args)?.1.is_empty())),
        ("search", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            for (depth, item) in items.iter().rev().enumerate() {
                if equals(rt, item, &args[1])? {
                    return Ok(Value::I(depth as i32 + 1));
                }
            }
            Ok(Value::I(-1))
        },
        ("removeAllElements", _) => |rt, _, args| {
            let obj = list_items(rt, args)?.0;
            set_items(&obj, Vec::new());
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

fn collection_method(owner: &str, name: &str, descriptor: &str) -> Option<Native> {
    let is_set = matches!(owner, "java/util/Set" | "java/util/HashSet" | "java/util/LinkedHashSet" | "java/util/TreeSet" | "java/util/concurrent/ConcurrentSkipListSet" | "java/util/concurrent/CopyOnWriteArraySet" | "java/util/SortedSet" | "java/util/NavigableSet");
    let native: Native = match (name, descriptor) {
        // Capacity hints: the Rust vectors size themselves.
        ("trimToSize" | "ensureCapacity", _) => |_, _, _| Ok(Value::Void),
        ("<init>", "()V" | "(I)V") if is_set => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Set(Vec::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", "(IF)V") if is_set => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Set(Vec::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", "(Ljava/util/Comparator;)V") if is_set => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Set(Vec::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", _) if is_set => |rt, _, args| {
            // A copy of another collection, without duplicates.
            let items = list_items(rt, &args[1..])?.1;
            let mut unique: Vec<Value> = Vec::with_capacity(items.len());
            for item in items {
                let mut seen = false;
                for known in &unique {
                    if equals(rt, known, &item)? {
                        seen = true;
                        break;
                    }
                }
                if !seen {
                    unique.push(item);
                }
            }
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Set(unique));
            }
            Ok(Value::Void)
        },
        ("<init>", "()V" | "(I)V") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::List(Vec::new()));
            }
            Ok(Value::Void)
        },
        ("<init>", _) => |rt, _, args| {
            let items = list_items(rt, &args[1..])?.1;
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::List(items));
            }
            Ok(Value::Void)
        },
        // of(...) holds its arguments (or the varargs array's elements); copyOf(collection) the collection's
        // elements, whatever collection it is.
        ("copyOf", _) if is_set => |rt, _, args| {
            let mut items: Vec<Value> = Vec::new();
            for item in crate::inherit::elements(rt, &args[0])? {
                let mut present = false;
                for existing in &items {
                    if equals(rt, existing, &item)? {
                        present = true;
                        break;
                    }
                }
                if !present {
                    items.push(item);
                }
            }
            Ok(Value::of(Obj::new(Kind::Set(items))))
        },
        ("of", _) if is_set => |_, _, args| Ok(Value::of(Obj::new(Kind::Set(varargs_all(args))))),
        ("copyOf", _) => |rt, _, args| Ok(new_list(crate::inherit::elements(rt, &args[0])?)),
        ("of", _) => |_, _, args| Ok(new_list(varargs_all(args))),
        ("push" | "addFirst" | "offerFirst", _) => |rt, descriptor, args| {
            if in_list(args, |items| { items.insert(0, args[1].clone()); Some(Value::Void) }).is_some() { return Ok(if descriptor.ends_with(")Z") { boolean(true) } else { Value::Void }); }
            let (obj, mut items) = list_items(rt, args)?;
            items.insert(0, args[1].clone());
            set_items(&obj, items);
            Ok(if descriptor.ends_with(")Z") { boolean(true) } else { Value::Void })
        },
        ("removeLast", _) => |rt, _, args| {
            if let Some(done) = in_list(args, Vec::pop) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            let last = items.pop().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))?;
            set_items(&obj, items);
            Ok(last)
        },
        ("pollLast", _) => |rt, _, args| {
            if let Some(done) = in_list(args, |items| Some(items.pop().unwrap_or_else(Value::null))) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            match items.pop() {
                Some(last) => {
                    set_items(&obj, items);
                    Ok(last)
                }
                None => Ok(Value::null()),
            }
        },
        ("lastIndexOf", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            for (index, item) in items.iter().enumerate().rev() {
                if equals(rt, item, &args[1])? {
                    return Ok(Value::I(index as i32));
                }
            }
            Ok(Value::I(-1))
        },
        ("containsAll", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            for wanted in crate::inherit::elements(rt, &args[1])? {
                let mut found = false;
                for item in &items {
                    if equals(rt, item, &wanted)? {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        },
        ("removeAll", _) => |rt, _, args| filter_by(rt, args, false),
        ("retainAll", _) => |rt, _, args| filter_by(rt, args, true),
        ("subList", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            let (from, to) = (args[1].i(), args[2].i());
            if from < 0 || to as usize > items.len() || from > to {
                return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("fromIndex: {from}, toIndex: {to}, size: {}", items.len()))));
            }
            Ok(new_list(items[from as usize..to as usize].to_vec()))
        },
        ("reversed", _) => |rt, _, args| {
            let mut items = list_items(rt, args)?.1;
            items.reverse();
            Ok(new_list(items))
        },
        ("descendingIterator", _) => |rt, _, args| {
            let mut items = list_items(rt, args)?.1;
            items.reverse();
            Ok(Value::of(Obj::new(Kind::Iter { items, at: 0, source: None, removed: 0 })))
        },
        ("replaceAll", _) => |rt, _, args| {
            let (obj, items) = list_items(rt, args)?;
            let operator = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let mut replaced = Vec::new();
            for item in items {
                replaced.push(rt.call_functional(&operator, "apply", "(Ljava/lang/Object;)Ljava/lang/Object;", &[item])?);
            }
            set_items(&obj, replaced);
            Ok(Value::Void)
        },
        ("add" | "addLast" | "offer" | "offerLast", "(Ljava/lang/Object;)Z" | "(Ljava/lang/Object;)V") => |rt, _, args| {
            // A list, or a set and a plain element: added in place.
            if let Some(obj) = args.first().and_then(Value::r) {
                let mut held = obj.borrow_mut();
                match &mut *held {
                    Kind::List(items) => {
                        items.push(args[1].clone());
                        return Ok(boolean(true));
                    }
                    Kind::Set(items) => {
                        if let Some(present) = find_plain_item(items, &args[1]) {
                            if present.is_some() {
                                return Ok(boolean(false));
                            }
                            items.push(args[1].clone());
                            return Ok(boolean(true));
                        }
                    }
                    _ => {}
                }
            }
            let (obj, mut items) = list_items(rt, args)?;
            let is_set = matches!(&*obj.borrow(), Kind::Set(_));
            if is_set {
                for item in &items {
                    if equals(rt, item, &args[1])? {
                        return Ok(boolean(false));
                    }
                }
            }
            items.push(args[1].clone());
            set_items(&obj, items);
            Ok(boolean(true))
        },
        ("add", "(ILjava/lang/Object;)V") => |rt, _, args| {
            if let Some(done) = in_list(args, |items| { let at = usize::try_from(args[1].i()).ok().filter(|at| *at <= items.len())?; items.insert(at, args[2].clone()); Some(Value::Void) }) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            let at = usize::try_from(args[1].i()).ok().filter(|at| *at <= items.len()).ok_or_else(|| rt.throwable("java/lang/IndexOutOfBoundsException", None))?;
            items.insert(at, args[2].clone());
            set_items(&obj, items);
            Ok(Value::Void)
        },
        ("addAll", _) => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            let more = list_items(rt, &args[1..])?.1;
            let changed = !more.is_empty();
            items.extend(more);
            set_items(&obj, items);
            Ok(boolean(changed))
        },
        ("get", _) => |rt, _, args| {
            if let Some(obj) = args.first().and_then(Value::r)
                && let Kind::List(items) = &*obj.borrow()
            {
                let at = check_index(rt, args[1].i(), items.len())?;
                return Ok(items[at].clone());
            }
            let items = list_items(rt, args)?.1;
            let at = check_index(rt, args[1].i(), items.len())?;
            Ok(items[at].clone())
        },
        ("peek" | "peekFirst", _) => |rt, _, args| Ok(list_items(rt, args)?.1.first().cloned().unwrap_or_else(Value::null)),
        ("peekLast", _) => |rt, _, args| Ok(list_items(rt, args)?.1.last().cloned().unwrap_or_else(Value::null)),
        // getFirst, element and getLast need an element.
        ("getFirst" | "element", _) => |rt, _, args| list_items(rt, args)?.1.first().cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None)),
        ("getLast", _) => |rt, _, args| list_items(rt, args)?.1.last().cloned().ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None)),
        ("set", _) => |rt, _, args| {
            if let Some(done) = in_list(args, |items| { let at = usize::try_from(args[1].i()).ok().filter(|at| *at < items.len())?; Some(std::mem::replace(&mut items[at], args[2].clone())) }) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            let at = check_index(rt, args[1].i(), items.len())?;
            let previous = std::mem::replace(&mut items[at], args[2].clone());
            set_items(&obj, items);
            Ok(previous)
        },
        ("remove", "(I)Ljava/lang/Object;") => |rt, _, args| {
            if let Some(done) = in_list(args, |items| { let at = usize::try_from(args[1].i()).ok().filter(|at| *at < items.len())?; Some(items.remove(at)) }) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            let at = check_index(rt, args[1].i(), items.len())?;
            let removed = items.remove(at);
            set_items(&obj, items);
            Ok(removed)
        },
        ("remove", "()Ljava/lang/Object;") => |rt, _, args| {
            // Queue.remove(): the head, which must be there.
            let (obj, mut items) = list_items(rt, args)?;
            if items.is_empty() {
                return Err(rt.throwable("java/util/NoSuchElementException", None));
            }
            let head = items.remove(0);
            set_items(&obj, items);
            Ok(head)
        },
        ("remove", _) => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            for at in 0..items.len() {
                if equals(rt, &items[at], &args[1])? {
                    items.remove(at);
                    set_items(&obj, items);
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        ("pop" | "removeFirst", "()Ljava/lang/Object;") => |rt, _, args| {
            if let Some(done) = in_list(args, |items| (!items.is_empty()).then(|| items.remove(0))) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            if items.is_empty() {
                return Err(rt.throwable("java/util/NoSuchElementException", None));
            }
            let head = items.remove(0);
            set_items(&obj, items);
            Ok(head)
        },
        ("poll" | "pop" | "removeFirst" | "pollFirst", _) => |rt, _, args| {
            if let Some(done) = in_list(args, |items| Some(if items.is_empty() { Value::null() } else { items.remove(0) })) { return Ok(done); }
            let (obj, mut items) = list_items(rt, args)?;
            let first = if items.is_empty() { Value::null() } else { items.remove(0) };
            set_items(&obj, items);
            Ok(first)
        },
        ("contains", _) => |rt, _, args| {
            if let Some(obj) = args.first().and_then(Value::r)
                && let Kind::List(items) | Kind::Set(items) = &*obj.borrow()
                && let Some(found) = find_plain_item(items, &args[1])
            {
                return Ok(boolean(found.is_some()));
            }
            let items = list_items(rt, args)?.1;
            for item in &items {
                if equals(rt, item, &args[1])? {
                    return Ok(boolean(true));
                }
            }
            Ok(boolean(false))
        },
        ("indexOf", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            for (at, item) in items.iter().enumerate() {
                if equals(rt, item, &args[1])? {
                    return Ok(Value::I(at as i32));
                }
            }
            Ok(Value::I(-1))
        },
        ("size", _) => |rt, _, args| Ok(Value::I(collection_len(rt, args)? as i32)),
        ("isEmpty", _) => |rt, _, args| Ok(boolean(collection_len(rt, args)? == 0)),
        ("clear", _) => |rt, _, args| {
            if let Some(done) = in_list(args, |items| { items.clear(); Some(Value::Void) }) { return Ok(done); }
            let (obj, _) = list_items(rt, args)?;
            set_items(&obj, Vec::new());
            Ok(Value::Void)
        },
        ("stream" | "parallelStream", _) => |rt, _, args| Ok(Value::of(Obj::new(Kind::Stream(list_items(rt, args)?.1)))),
        ("iterator" | "listIterator", _) => |rt, _, args| {
            let (obj, items) = list_items(rt, args)?;
            let source = matches!(&*obj.borrow(), Kind::List(_) | Kind::Set(_) | Kind::Map(_) | Kind::MapView(..)).then_some(obj.clone());
            Ok(Value::of(Obj::new(Kind::Iter { items, at: 0, source, removed: 0 })))
        },
        ("forEach", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            let callback = args[1].r().ok_or_else(|| rt.null_pointer())?;
            for item in items {
                rt.call_functional(&callback, "accept", "(Ljava/lang/Object;)V", &[item])?;
            }
            Ok(Value::Void)
        },
        ("removeIf", _) => |rt, _, args| {
            let (obj, items) = list_items(rt, args)?;
            let callback = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let mut kept = Vec::new();
            let mut removed = false;
            for item in items {
                if rt.call_functional(&callback, "test", "(Ljava/lang/Object;)Z", &[item.clone()])?.z() {
                    removed = true;
                } else {
                    kept.push(item);
                }
            }
            set_items(&obj, kept);
            Ok(boolean(removed))
        },
        ("sort", _) => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            sort_with(rt, &mut items, args.get(1).and_then(Value::r))?;
            set_items(&obj, items);
            Ok(Value::Void)
        },
        ("toArray", _) => |rt, _, args| {
            let items = list_items(rt, args)?.1;
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref("java/lang/Object".to_owned(), items.iter().map(Value::r).collect())))))
        },
        _ => return None,
    };
    Some(native)
}

fn varargs_all(args: &[Value]) -> Vec<Value> {
    if args.len() == 1
        && let Some(obj) = args[0].r()
        && let Kind::Array(array) = &*obj.borrow()
    {
        return array.values();
    }
    args.to_vec()
}

pub fn sort_with(rt: &mut Rt<'_>, items: &mut [Value], comparator: Ref) -> JResult<()> {
    // Insertion sort keeps the comparisons in Rust code that may call back into the mod.
    for index in 1..items.len() {
        let mut at = index;
        while at > 0 {
            let order = match &comparator {
                Some(callback) => rt.call_functional(callback, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[items[at - 1].clone(), items[at].clone()])?.i(),
                None => compare_natural(rt, &items[at - 1], &items[at])?,
            };
            if order <= 0 {
                break;
            }
            items.swap(at - 1, at);
            at -= 1;
        }
    }
    Ok(())
}

/// Where a list iterator is: the index `next()` would return.
fn iterator_index(rt: &Rt<'_>, args: &[Value]) -> JResult<i32> {
    let obj = receiver(rt, args)?;
    let at = match &*obj.borrow() {
        Kind::Iter { at, removed, .. } => (*at - (*removed).min(*at)) as i32,
        _ => 0,
    };
    Ok(at)
}

fn iterator_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "hasNext" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let more = match &*obj.borrow() {
                Kind::Iter { items, at, .. } => *at < items.len(),
                _ => false,
            };
            Ok(boolean(more))
        },
        "next" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let next = match &mut *obj.borrow_mut() {
                Kind::Iter { items, at, .. } if *at < items.len() => {
                    *at += 1;
                    Some(items[*at - 1].clone())
                }
                _ => None,
            };
            next.ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
        },
        "hasPrevious" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let more = matches!(&*obj.borrow(), Kind::Iter { at, .. } if *at > 0);
            Ok(boolean(more))
        },
        "previous" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let previous = match &mut *obj.borrow_mut() {
                Kind::Iter { items, at, .. } if *at > 0 => {
                    *at -= 1;
                    items.get(*at).cloned()
                }
                _ => None,
            };
            previous.ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
        },
        "nextIndex" => |rt, _, args| Ok(Value::I(iterator_index(rt, args)?)),
        "previousIndex" => |rt, _, args| Ok(Value::I(iterator_index(rt, args)? - 1)),
        "remove" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let target = match &mut *obj.borrow_mut() {
                Kind::Iter { at, source: Some(source), removed, .. } if *at > *removed => {
                    let index = *at - 1 - *removed;
                    *removed += 1;
                    Some((source.clone(), index))
                }
                Kind::Iter { source: Some(_), .. } => return Err(rt.throwable("java/lang/IllegalStateException", None)),
                _ => None,
            };
            let Some((source, index)) = target else {
                return Err(rt.throwable("java/lang/UnsupportedOperationException", Some("remove".to_owned())));
            };
            remove_at(&source, index);
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

/// `Arrays.sort` and `parallelSort`: primitives by value (doubles and floats in `Double.compare` order), objects by
/// natural order or the comparator, over the whole array or `[from, to)`. Stable, as Java's object sort is.
fn sort_array(rt: &mut Rt<'_>, descriptor: &str, args: &[Value]) -> JResult<Value> {
    let array = args[0].r().ok_or_else(|| rt.null_pointer())?;
    let values = match &*array.borrow() {
        Kind::Array(items) => items.values(),
        _ => return Err(rt.throwable("java/lang/ClassCastException", Some("not an array".to_owned()))),
    };
    let ranged = descriptor.contains("II") ;
    let (from, to) = if ranged { (args[1].i(), args[2].i()) } else { (0, values.len() as i32) };
    if from < 0 || to as usize > values.len() || from > to {
        return Err(rt.throwable("java/lang/ArrayIndexOutOfBoundsException", Some(format!("Array index out of range: {to}"))));
    }
    let comparator = if descriptor.contains("Ljava/util/Comparator;") { args.last().and_then(Value::r) } else { None };
    let mut slice = values[from as usize..to as usize].to_vec();
    match descriptor.as_bytes()[2] {
        b'L' => sort_with(rt, &mut slice, comparator)?,
        b'D' | b'F' => slice.sort_by(|a, b| a.d().total_cmp(&b.d())),
        b'J' => slice.sort_by_key(Value::j),
        _ => slice.sort_by_key(Value::i),
    }
    for (offset, value) in slice.iter().enumerate() {
        rt.array_store(&Some(array.clone()), from + offset as i32, value.clone())?;
    }
    Ok(Value::Void)
}

fn arrays_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "sort" | "parallelSort" => |rt, descriptor, args| sort_array(rt, descriptor, args),
        "setAll" => |rt, descriptor, args| {
            let length = rt.array_length(&args[0].r())?;
            let generator = args[1].r().ok_or_else(|| rt.null_pointer())?;
            let (method, signature) = match descriptor {
                d if d.starts_with("([I") => ("applyAsInt", "(I)I"),
                d if d.starts_with("([J") => ("applyAsLong", "(I)J"),
                d if d.starts_with("([D") => ("applyAsDouble", "(I)D"),
                _ => ("apply", "(I)Ljava/lang/Object;"),
            };
            for index in 0..length {
                let value = rt.call_functional(&generator, method, signature, &[Value::I(index)])?;
                rt.array_store(&args[0].r(), index, value)?;
            }
            Ok(Value::Void)
        },
        "deepToString" => |rt, _, args| Ok(string(deep_text(rt, &args[0]))),
        "asList" => |_, _, args| Ok(new_list(varargs(args, 0))),
        "stream" => |_, _, args| Ok(Value::of(Obj::new(Kind::Stream(varargs(args, 0))))),
        "toString" => |rt, _, args| {
            let items = varargs(args, 0);
            let parts: Vec<String> = items.iter().map(|item| text_of_value(rt, item)).collect();
            Ok(string(format!("[{}]", parts.join(", "))))
        },
        "fill" => |rt, _, args| {
            let length = rt.array_length(&args[0].r())?;
            for index in 0..length {
                rt.array_store(&args[0].r(), index, args[1].clone())?;
            }
            Ok(Value::Void)
        },
        "copyOf" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let length = args[1].i();
            if length < 0 {
                return Err(rt.throwable("java/lang/NegativeArraySizeException", Some(length.to_string())));
            }
            let copy = match &*obj.borrow() {
                Kind::Array(array) => array.range(0, length as usize),
                _ => return Err(rt.unsupported("Arrays.copyOf on this value")),
            };
            Ok(Value::of(Obj::new(Kind::Array(copy))))
        },
        "copyOfRange" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let (from, to) = (args[1].i(), args[2].i());
            let length = match &*obj.borrow() {
                Kind::Array(array) => array.len() as i32,
                _ => return Err(rt.unsupported("Arrays.copyOfRange on this value")),
            };
            if from < 0 || from > length {
                return Err(rt.throwable("java/lang/ArrayIndexOutOfBoundsException", Some(format!("Index {from} out of bounds for length {length}"))));
            }
            if from > to {
                return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("{from} > {to}"))));
            }
            let copy = match &*obj.borrow() {
                Kind::Array(array) => array.range(from as usize, to as usize),
                _ => unreachable!(),
            };
            Ok(Value::of(Obj::new(Kind::Array(copy))))
        },
        "equals" => |rt, _, args| {
            let (left, right) = (args[0].r(), args[1].r());
            Ok(boolean(match (left, right) {
                (None, None) => true,
                (Some(left), Some(right)) => {
                    let (a, b) = match (&*left.borrow(), &*right.borrow()) {
                        (Kind::Array(a), Kind::Array(b)) => (a.values(), b.values()),
                        _ => return Ok(boolean(false)),
                    };
                    if a.len() != b.len() {
                        return Ok(boolean(false));
                    }
                    for (x, y) in a.iter().zip(&b) {
                        if !equals(rt, x, y)? {
                            return Ok(boolean(false));
                        }
                    }
                    true
                }
                _ => false,
            }))
        },
        "hashCode" => |rt, _, args| {
            let Some(obj) = args[0].r() else { return Ok(Value::I(0)) };
            let items = match &*obj.borrow() {
                Kind::Array(array) => array.values(),
                _ => Vec::new(),
            };
            let mut hash = 1i32;
            for item in &items {
                let element = match item {
                    Value::I(number) => *number,
                    Value::J(number) => (*number ^ (*number >> 32)) as i32,
                    Value::F(number) => number.to_bits() as i32,
                    Value::D(number) => (number.to_bits() ^ (number.to_bits() >> 32)) as i32,
                    Value::R(Some(_)) => hash_code(rt, item)?,
                    _ => 0,
                };
                hash = hash.wrapping_mul(31).wrapping_add(element);
            }
            Ok(Value::I(hash))
        },
        "binarySearch" => |rt, _, args| {
            let obj = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let items = match &*obj.borrow() {
                Kind::Array(array) => array.values(),
                _ => Vec::new(),
            };
            let key = args.last().cloned().unwrap_or_default();
            let (mut low, mut high) = (0i32, items.len() as i32 - 1);
            while low <= high {
                let middle = (low + high) >> 1;
                let order = compare_natural(rt, &items[middle as usize], &key)?;
                if order < 0 {
                    low = middle + 1;
                } else if order > 0 {
                    high = middle - 1;
                } else {
                    return Ok(Value::I(middle));
                }
            }
            Ok(Value::I(-(low + 1)))
        },
        _ => return None,
    };
    Some(native)
}

fn collections_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "binarySearch" => |rt, _, args| {
            let items = crate::inherit::elements(rt, &args[0])?;
            let comparator = args.get(2).and_then(Value::r);
            let (mut low, mut high) = (0i32, items.len() as i32 - 1);
            while low <= high {
                let middle = (low + high) >> 1;
                let order = match &comparator {
                    Some(comparator) => rt.call_functional(comparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[items[middle as usize].clone(), args[1].clone()])?.i(),
                    None => compare_natural(rt, &items[middle as usize], &args[1])?,
                };
                match order.cmp(&0) {
                    std::cmp::Ordering::Less => low = middle + 1,
                    std::cmp::Ordering::Greater => high = middle - 1,
                    std::cmp::Ordering::Equal => return Ok(Value::I(middle)),
                }
            }
            Ok(Value::I(-(low + 1)))
        },
        "enumeration" => |rt, _, args| {
            let items = crate::inherit::elements(rt, &args[0])?;
            Ok(Value::of(Obj::new(Kind::Iter { items, at: 0, source: None, removed: 0 })))
        },
        "unmodifiableList" | "unmodifiableSet" | "unmodifiableMap" | "unmodifiableCollection" | "synchronizedList" | "synchronizedMap" => |_, _, args| Ok(args[0].clone()),
        "unmodifiableSortedSet" | "unmodifiableSortedMap" | "unmodifiableNavigableMap" | "unmodifiableNavigableSet" | "unmodifiableSequencedCollection" | "synchronizedSet" | "synchronizedCollection" | "checkedList" | "checkedMap" | "checkedSet" => |_, _, args| Ok(args[0].clone()),
        "reverse" => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            items.reverse();
            set_items(&obj, items);
            Ok(Value::Void)
        },
        "swap" => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            let first = check_index(rt, args[1].i(), items.len())?;
            let second = check_index(rt, args[2].i(), items.len())?;
            items.swap(first, second);
            set_items(&obj, items);
            Ok(Value::Void)
        },
        "rotate" => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            if !items.is_empty() {
                let distance = args[1].i().rem_euclid(items.len() as i32) as usize;
                items.rotate_right(distance);
                set_items(&obj, items);
            }
            Ok(Value::Void)
        },
        "fill" => |rt, _, args| {
            let (obj, items) = list_items(rt, args)?;
            let filled = vec![args[1].clone(); items.len()];
            set_items(&obj, filled);
            Ok(Value::Void)
        },
        "frequency" => |rt, _, args| {
            let items = crate::inherit::elements(rt, &args[0])?;
            let mut count = 0;
            for item in &items {
                if equals(rt, item, &args[1])? {
                    count += 1;
                }
            }
            Ok(Value::I(count))
        },
        "newSetFromMap" => |_, _, _| Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
        "nCopies" => |_, _, args| Ok(new_list(vec![args[1].clone(); args[0].i().max(0) as usize])),
        "singleton" => |_, _, args| Ok(Value::of(Obj::new(Kind::Set(vec![args[0].clone()])))),
        "singletonMap" => |_, _, args| Ok(Value::of(Obj::new(Kind::Map(vec![(args[0].clone(), args[1].clone())].into())))),
        "addAll" => |rt, _, args| {
            let extra: Vec<Value> = match args.get(1).and_then(Value::r) {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(array) => array.values(),
                    _ => args[1..].to_vec(),
                },
                None => Vec::new(),
            };
            let mut changed = false;
            for item in extra {
                changed |= rt.invoke(Call::Interface, "java/util/Collection", "add", "(Ljava/lang/Object;)Z", &[args[0].clone(), item])?.z();
            }
            Ok(boolean(changed))
        },
        "max" => |rt, descriptor, args| collection_extreme(rt, descriptor, args, true),
        "min" => |rt, descriptor, args| collection_extreme(rt, descriptor, args, false),
        "emptyList" => |_, _, _| Ok(new_list(Vec::new())),
        "emptyMap" => |_, _, _| Ok(Value::of(Obj::new(Kind::Map(JMap::new())))),
        "emptySet" => |_, _, _| Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
        "emptyIterator" | "emptyListIterator" => |_, _, _| Ok(Value::of(Obj::new(Kind::Iter { items: Vec::new(), at: 0, source: None, removed: 0 }))),
        "singletonList" => |_, _, args| Ok(new_list(vec![args[0].clone()])),
        "sort" => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            sort_with(rt, &mut items, args.get(1).and_then(Value::r))?;
            set_items(&obj, items);
            Ok(Value::Void)
        },
        "shuffle" => |rt, _, args| {
            let (obj, mut items) = list_items(rt, args)?;
            for index in (1..items.len()).rev() {
                let other = (rt.next_random() * (index + 1) as f64) as usize;
                items.swap(index, other);
            }
            set_items(&obj, items);
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

/// `toString`, `equals` and `hashCode` of a record, as `ObjectMethods.bootstrap` generates them.
pub fn record_method(rt: &mut Rt<'_>, name: &str, fields: &[&str], args: &[Value]) -> JResult<Value> {
    let this = args.first().and_then(Value::r).ok_or_else(|| rt.null_pointer())?;
    let read = |obj: &Obj, field: &str| -> Value {
        match &*obj.borrow() {
            Kind::Instance { fields, .. } => fields.iter().find(|(name, _)| *name == field).map_or_else(Value::null, |(_, value)| value.clone()),
            _ => Value::null(),
        }
    };
    match name {
        "toString" => {
            let class = rt.class_name(&this);
            let simple = class.rsplit('/').next().unwrap_or(&class).rsplit('$').next().unwrap_or_default().to_owned();
            let mut parts = Vec::new();
            for field in fields {
                let value = read(&this, field);
                parts.push(format!("{field}={}", text_of_value(rt, &value)));
            }
            Ok(string(format!("{simple}[{}]", parts.join(", "))))
        }
        "hashCode" => {
            let mut hash = 0i32;
            for field in fields {
                let value = read(&this, field);
                hash = hash.wrapping_mul(31).wrapping_add(hash_code(rt, &value)?);
            }
            Ok(Value::I(hash))
        }
        "equals" => {
            let Some(other) = args.get(1).and_then(Value::r) else {
                return Ok(boolean(false));
            };
            if rt.class_name(&other) != rt.class_name(&this) {
                return Ok(boolean(false));
            }
            for field in fields {
                if !equals(rt, &read(&this, field), &read(&other, field))? {
                    return Ok(boolean(false));
                }
            }
            Ok(boolean(true))
        }
        _ => Err(rt.unsupported(&format!("record method {name}"))),
    }
}

/// A case label of a pattern or enum `switch`.
pub enum Label {
    Class(&'static str),
    Text(&'static str),
    Int(i32),
    Other,
}

/// `SwitchBootstraps.typeSwitch` and `enumSwitch`: the index of the first label at or after `restart` that matches.
pub fn type_switch(rt: &mut Rt<'_>, labels: &[Label], args: &[Value]) -> JResult<i32> {
    let Some(selector) = args.first().and_then(Value::r) else {
        return Ok(-1);
    };
    let restart = args.get(1).map_or(0, Value::i).max(0) as usize;
    let enum_name = match &*selector.borrow() {
        Kind::Instance { fields, .. } => fields.iter().find(|(name, _)| *name == ENUM_NAME_FIELD).and_then(|(_, value)| value.r()).and_then(|text| text.as_str()),
        _ => None,
    };
    for (index, label) in labels.iter().enumerate().skip(restart) {
        let matched = match label {
            Label::Class(class) => rt.instance_of(&Some(selector.clone()), class),
            Label::Text(text) => selector.as_str().as_deref() == Some(*text) || enum_name.as_deref() == Some(*text),
            Label::Int(value) => selector.unboxed().is_some_and(|boxed| boxed.i() == *value),
            Label::Other => false,
        };
        if matched {
            return Ok(index as i32);
        }
    }
    Ok(labels.len() as i32)
}

fn comparator(keys: Vec<CompareKey>) -> Value {
    Value::of(Obj::new(Kind::Comparator(keys)))
}

fn key_of(kind: u8, extract: Option<Obj>) -> CompareKey {
    CompareKey { extract, kind, nested: None, reversed: false }
}

/// The steps of a comparator: those of a built one, or one step delegating to a lambda comparator.
fn keys_of(value: &Value) -> Vec<CompareKey> {
    match value.r() {
        Some(obj) => {
            let built = match &*obj.borrow() {
                Kind::Comparator(keys) => Some(keys.clone()),
                _ => None,
            };
            built.unwrap_or_else(|| vec![CompareKey { extract: None, kind: b'L', nested: Some(obj), reversed: false }])
        }
        None => vec![key_of(b'L', None)],
    }
}

fn comparator_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "comparingInt" => |_, _, args| Ok(comparator(vec![key_of(b'I', args[0].r())])),
        "comparingLong" => |_, _, args| Ok(comparator(vec![key_of(b'J', args[0].r())])),
        "comparingDouble" => |_, _, args| Ok(comparator(vec![key_of(b'D', args[0].r())])),
        "comparing" if descriptor.contains("Ljava/util/Comparator;)") => |_, _, args| Ok(comparator(vec![CompareKey { extract: args[0].r(), kind: b'L', nested: args[1].r(), reversed: false }])),
        "comparing" => |_, _, args| Ok(comparator(vec![key_of(b'L', args[0].r())])),
        "naturalOrder" => |_, _, _| Ok(comparator(vec![key_of(b'L', None)])),
        "reverseOrder" => |_, _, _| Ok(comparator(vec![CompareKey { extract: None, kind: b'L', nested: None, reversed: true }])),
        "reversed" => |_, _, args| Ok(comparator(vec![CompareKey { extract: None, kind: b'L', nested: args[0].r(), reversed: true }])),
        "thenComparing" => |_, descriptor, args| {
            let mut keys = keys_of(&args[0]);
            if descriptor.starts_with("(Ljava/util/function/Function;") {
                keys.push(CompareKey { extract: args[1].r(), kind: b'L', nested: args.get(2).and_then(Value::r), reversed: false });
            } else {
                keys.extend(keys_of(&args[1]));
            }
            Ok(comparator(keys))
        },
        "thenComparingInt" => |_, _, args| {
            let mut keys = keys_of(&args[0]);
            keys.push(key_of(b'I', args[1].r()));
            Ok(comparator(keys))
        },
        "thenComparingLong" => |_, _, args| {
            let mut keys = keys_of(&args[0]);
            keys.push(key_of(b'J', args[1].r()));
            Ok(comparator(keys))
        },
        "thenComparingDouble" => |_, _, args| {
            let mut keys = keys_of(&args[0]);
            keys.push(key_of(b'D', args[1].r()));
            Ok(comparator(keys))
        },
        "compare" => |rt, _, args| {
            let keys = keys_of(&args[0]);
            compare_with(rt, &keys, &args[1], &args[2]).map(Value::I)
        },
        _ => return None,
    };
    Some(native)
}

/// Compares two values with a built comparator.
pub fn compare_with(rt: &mut Rt<'_>, keys: &[CompareKey], left: &Value, right: &Value) -> JResult<i32> {
    for key in keys {
        let (a, b) = match &key.extract {
            Some(extract) => {
                let (method, descriptor) = match key.kind {
                    b'I' => ("applyAsInt", "(Ljava/lang/Object;)I"),
                    b'J' => ("applyAsLong", "(Ljava/lang/Object;)J"),
                    b'D' => ("applyAsDouble", "(Ljava/lang/Object;)D"),
                    _ => ("apply", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                };
                (rt.call_functional(extract, method, descriptor, std::slice::from_ref(left))?, rt.call_functional(extract, method, descriptor, std::slice::from_ref(right))?)
            }
            // Map.Entry.comparingByKey and comparingByValue.
            None if matches!(key.kind, b'K' | b'V') => {
                let (method, at) = if key.kind == b'K' { ("getKey", 0) } else { ("getValue", 1) };
                let mut part = |value: &Value| -> JResult<Value> {
                    let direct = value.r().and_then(|obj| match &*obj.borrow() {
                        Kind::Entry { key, value, .. } => Some(if at == 0 { key.clone() } else { value.clone() }),
                        _ => None,
                    });
                    match direct {
                        Some(found) => Ok(found),
                        None => rt.invoke(Call::Interface, "java/util/Map$Entry", method, "()Ljava/lang/Object;", std::slice::from_ref(value)),
                    }
                };
                (part(left)?, part(right)?)
            }
            None => (left.clone(), right.clone()),
        };
        let mut order = match (&key.nested, key.kind) {
            (Some(nested), _) => rt.call_functional(nested, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[a, b])?.i(),
            (None, b'I') => a.i().cmp(&b.i()) as i32,
            (None, b'J') => a.j().cmp(&b.j()) as i32,
            (None, b'D') => a.d().total_cmp(&b.d()) as i32,
            // String.CASE_INSENSITIVE_ORDER: char by char, upper-cased then lower-cased, as compareToIgnoreCase.
            (None, b'C') => {
                let fold = |value: &Value| -> Vec<u16> { value.r().and_then(|obj| obj.as_str()).unwrap_or_default().encode_utf16().map(|unit| char::from_u32(u32::from(unit)).map_or(unit, |c| c.to_uppercase().next().unwrap_or(c).to_lowercase().next().unwrap_or(c) as u16)).collect() };
                let (x, y) = (fold(&a), fold(&b));
                x.iter().zip(&y).find(|(p, q)| p != q).map_or(x.len() as i32 - y.len() as i32, |(p, q)| i32::from(*p) - i32::from(*q))
            }
            (None, _) => compare_natural(rt, &a, &b)?,
        };
        if key.reversed {
            order = -order;
        }
        if order != 0 {
            return Ok(order);
        }
    }
    Ok(0)
}

/// `Comparable.compareTo` order: numbers by value, strings by UTF-16 units, mod objects through their own `compareTo`.
pub fn compare_natural_values(rt: &mut Rt<'_>, left: &Value, right: &Value) -> JResult<i32> {
    compare_natural(rt, left, right)
}

pub fn compare_natural(rt: &mut Rt<'_>, left: &Value, right: &Value) -> JResult<i32> {
    let (Some(a), Some(b)) = (left.r(), right.r()) else {
        return Err(rt.null_pointer());
    };
    if let (Some(x), Some(y)) = (a.unboxed(), b.unboxed()) {
        return Ok(match (x, y) {
            (Value::J(x), Value::J(y)) => x.cmp(&y) as i32,
            (Value::I(x), Value::I(y)) => x.cmp(&y) as i32,
            (x, y) => x.d().total_cmp(&y.d()) as i32,
        });
    }
    if let (Some(x), Some(y)) = (a.as_str(), b.as_str()) {
        let (x, y): (Vec<u16>, Vec<u16>) = (x.encode_utf16().collect(), y.encode_utf16().collect());
        for (p, q) in x.iter().zip(&y) {
            if p != q {
                return Ok(i32::from(*p) - i32::from(*q));
            }
        }
        return Ok(x.len() as i32 - y.len() as i32);
    }
    let result = rt.invoke(Call::Virtual, "java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I", &[Value::of(a), Value::of(b)])?;
    Ok(result.i())
}

fn counter(rt: &Rt<'_>, args: &[Value]) -> JResult<(Obj, i64)> {
    let obj = receiver(rt, args)?;
    let count = match &*obj.borrow() {
        Kind::Atomic(value) => value.j(),
        _ => 0,
    };
    Ok((obj, count))
}

fn set_counter(obj: &Obj, count: i64) {
    obj.replace(Kind::Atomic(Value::J(count)));
}

/// `Semaphore` and `CountDownLatch` on one thread: taking what is there succeeds at once; waiting for more could
/// only wait forever (nothing else runs while a mod waits), so it fails with an error that says so.
fn counter_method(owner: &str, name: &str) -> Option<Native> {
    let native: Native = match (owner, name) {
        (_, "<init>") => |_, _, args| {
            if let Some(obj) = args[0].r() {
                set_counter(&obj, args.get(1).map_or(0, Value::j));
            }
            Ok(Value::Void)
        },
        ("java/util/concurrent/Semaphore", "acquire" | "acquireUninterruptibly") => |rt, descriptor, args| {
            let wanted = if descriptor.starts_with("(I)") { i64::from(args[1].i()) } else { 1 };
            let (obj, count) = counter(rt, args)?;
            if count < wanted {
                return Err(rt.throwable("java/lang/IllegalStateException", Some("Semaphore.acquire would wait forever: converted mods run on the server thread, so no other thread can release a permit".to_owned())));
            }
            set_counter(&obj, count - wanted);
            Ok(Value::Void)
        },
        ("java/util/concurrent/Semaphore", "tryAcquire") => |rt, descriptor, args| {
            let wanted = if descriptor.starts_with("(I") { i64::from(args[1].i()) } else { 1 };
            let (obj, count) = counter(rt, args)?;
            if count < wanted {
                return Ok(boolean(false));
            }
            set_counter(&obj, count - wanted);
            Ok(boolean(true))
        },
        ("java/util/concurrent/Semaphore", "release") => |rt, descriptor, args| {
            let added = if descriptor.starts_with("(I)") { i64::from(args[1].i()) } else { 1 };
            let (obj, count) = counter(rt, args)?;
            set_counter(&obj, count + added);
            Ok(Value::Void)
        },
        ("java/util/concurrent/Semaphore", "availablePermits") => |rt, _, args| Ok(Value::I(counter(rt, args)?.1 as i32)),
        ("java/util/concurrent/Semaphore", "drainPermits") => |rt, _, args| {
            let (obj, count) = counter(rt, args)?;
            set_counter(&obj, 0);
            Ok(Value::I(count.max(0) as i32))
        },
        ("java/util/concurrent/CountDownLatch", "countDown") => |rt, _, args| {
            let (obj, count) = counter(rt, args)?;
            set_counter(&obj, (count - 1).max(0));
            Ok(Value::Void)
        },
        ("java/util/concurrent/CountDownLatch", "getCount") => |rt, _, args| Ok(Value::J(counter(rt, args)?.1)),
        ("java/util/concurrent/CountDownLatch", "await") => |rt, descriptor, args| {
            let count = counter(rt, args)?.1;
            if descriptor.ends_with(")Z") {
                return Ok(boolean(count == 0));
            }
            if count > 0 {
                return Err(rt.throwable("java/lang/IllegalStateException", Some("CountDownLatch.await would wait forever: converted mods run on the server thread, so no other thread can count down".to_owned())));
            }
            Ok(Value::Void)
        },
        _ => return None,
    };
    Some(native)
}

/// Locks: Calcite runs converted mods on the server thread only, so locking always succeeds at once.
fn lock_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "<init>" => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Opaque("java/util/concurrent/locks/ReentrantLock".to_owned()));
            }
            Ok(Value::Void)
        },
        "lock" | "unlock" | "lockInterruptibly" | "unlockRead" | "unlockWrite" => |_, _, _| Ok(Value::Void),
        "tryLock" | "validate" => |_, _, _| Ok(boolean(true)),
        "readLock" | "writeLock" => |_, _, args| Ok(args[0].clone()),
        "tryOptimisticRead" | "readLockInterruptibly" | "writeLockInterruptibly" => |_, _, _| Ok(Value::J(1)),
        "isHeldByCurrentThread" | "isLocked" => |_, _, _| Ok(boolean(false)),
        _ => return None,
    };
    Some(native)
}

fn thread_state(rt: &Rt<'_>, args: &[Value]) -> Option<Obj> {
    let obj = args.first().and_then(Value::r)?;
    let is_thread = matches!(&*obj.borrow(), Kind::Thread { .. });
    let _ = rt;
    is_thread.then_some(obj)
}

/// The object whose `run` a thread calls: the mod's subclass, or the thread itself.
fn thread_runner(thread: &Obj) -> Obj {
    match &*thread.borrow() {
        Kind::Thread { outer: Some(outer), .. } => outer.clone(),
        _ => thread.clone(),
    }
}

fn is_queued(rt: &Rt<'_>, runner: &Obj) -> bool {
    rt.state.tasks.iter().any(|task| task.callback.same(runner))
}

fn thread_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "<init>" => |rt, descriptor, args| {
            let parameters = crate::descriptor::parameters(descriptor);
            let target = parameters.iter().position(|parameter| *parameter == "Ljava/lang/Runnable;").and_then(|at| args[at + 1].r());
            let name = match parameters.iter().position(|parameter| *parameter == "Ljava/lang/String;") {
                Some(at) => args[at + 1].r().map(|name| text_of(rt, &name)).unwrap_or_default(),
                None => format!("Thread-{}", rt.state.ticks),
            };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Thread { target, outer: None, name, daemon: false });
            }
            Ok(Value::Void)
        },
        "start" => |rt, _, args| {
            let thread = thread_state(rt, args).ok_or_else(|| rt.unsupported("starting this kind of thread"))?;
            let (daemon, name) = match &*thread.borrow() {
                Kind::Thread { daemon, name, .. } => (*daemon, name.clone()),
                _ => (false, String::new()),
            };
            if daemon {
                // A daemon thread is a background loop (a file watcher, a poller): running it on the server thread
                // would never return, so it does not run, and the log says so once.
                if rt.state.warned.insert(format!("daemon {name}")) {
                    let id = rt.state.mods.get(rt.state.current).map_or("?", |def| def.id);
                    rt.host.log(crate::host::LogLevel::Warn, id, &format!("the background thread '{name}' is not run: converted mods run on the server thread"));
                }
                return Ok(Value::Void);
            }
            let runner = thread_runner(&thread);
            let mod_index = rt.state.current;
            let due = rt.state.ticks + 1;
            rt.state.tasks.push(crate::executor::Task { due, callback: runner, callable: false, period: None, future: None, mod_index });
            Ok(Value::Void)
        },
        "run" => |rt, _, args| {
            let target = thread_state(rt, args).and_then(|thread| match &*thread.borrow() {
                Kind::Thread { target, .. } => target.clone(),
                _ => None,
            });
            if let Some(target) = target {
                rt.call_functional(&target, "run", "()V", &[])?;
            }
            Ok(Value::Void)
        },
        "join" => |rt, _, args| {
            // Waiting for a queued thread runs it now.
            let Some(thread) = thread_state(rt, args) else { return Ok(Value::Void) };
            let runner = thread_runner(&thread);
            if is_queued(rt, &runner) {
                rt.state.tasks.retain(|task| !task.callback.same(&runner));
                rt.call_functional(&runner, "run", "()V", &[])?;
            }
            Ok(Value::Void)
        },
        "isAlive" => |rt, _, args| Ok(boolean(thread_state(rt, args).is_some_and(|thread| is_queued(rt, &thread_runner(&thread))))),
        "setDaemon" => |rt, _, args| {
            if let Some(thread) = thread_state(rt, args)
                && let Kind::Thread { daemon, .. } = &mut *thread.borrow_mut()
            {
                *daemon = args[1].z();
            }
            Ok(Value::Void)
        },
        "isDaemon" => |rt, _, args| Ok(boolean(thread_state(rt, args).is_some_and(|thread| matches!(&*thread.borrow(), Kind::Thread { daemon: true, .. })))),
        "setName" => |rt, _, args| {
            let new_name = args[1].r().map(|name| text_of(rt, &name)).unwrap_or_default();
            if let Some(thread) = thread_state(rt, args)
                && let Kind::Thread { name, .. } = &mut *thread.borrow_mut()
            {
                *name = new_name;
            }
            Ok(Value::Void)
        },
        "getName" => |rt, _, args| match thread_state(rt, args) {
            Some(thread) => match &*thread.borrow() {
                Kind::Thread { name, .. } => Ok(string(name)),
                _ => Ok(string("Server thread")),
            },
            None => Ok(string("Server thread")),
        },
        "currentThread" => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/Thread".to_owned())))),
        "isInterrupted" | "interrupted" => |_, _, _| Ok(boolean(false)),
        "getId" | "threadId" => |_, _, _| Ok(Value::J(1)),
        "sleep" | "onSpinWait" | "yield" | "interrupt" | "setPriority" | "setUncaughtExceptionHandler" => |_, _, _| Ok(Value::Void),
        "getContextClassLoader" | "getThreadGroup" => |_, _, _| Ok(Value::of(Obj::new(Kind::Opaque("java/lang/ClassLoader".to_owned())))),
        _ => return None,
    };
    Some(native)
}

fn composite(composite: crate::value::Composite) -> Value {
    Value::of(Obj::new(Kind::Composite(composite)))
}

/// Default and static methods of the functional interfaces, and calls of their single method on built functions.
fn function_method(name: &str) -> Option<Native> {
    use crate::value::Composite;
    let native: Native = match name {
        "and" => |rt, _, args| Ok(composite(Composite::And(receiver(rt, args)?, args[1].r().ok_or_else(|| rt.null_pointer())?))),
        "or" => |rt, _, args| Ok(composite(Composite::Or(receiver(rt, args)?, args[1].r().ok_or_else(|| rt.null_pointer())?))),
        "negate" | "not" => |rt, _, args| Ok(composite(Composite::Negate(receiver(rt, args)?))),
        "identity" => |_, _, _| Ok(composite(Composite::Identity)),
        "isEqual" => |_, _, args| Ok(composite(Composite::IsEqual(args[0].clone()))),
        "andThen" => |rt, descriptor, args| {
            let first = receiver(rt, args)?;
            let second = args[1].r().ok_or_else(|| rt.null_pointer())?;
            Ok(composite(if descriptor.contains("Consumer") || descriptor.contains("Runnable") { Composite::Both(first, second) } else { Composite::Then(first, second) }))
        },
        "compose" => |rt, _, args| {
            let outer = receiver(rt, args)?;
            let inner = args[1].r().ok_or_else(|| rt.null_pointer())?;
            Ok(composite(Composite::Then(inner, outer)))
        },
        "test" | "apply" | "accept" | "get" | "run" | "applyAsInt" | "getAsBoolean" | "applyAsLong" | "applyAsDouble" => |rt, descriptor, args| {
            let callback = receiver(rt, args)?;
            let callback_descriptor: &'static str = descriptor;
            rt.call_functional(&callback, "apply", callback_descriptor, &args[1..])
        },
        _ => return None,
    };
    Some(native)
}

/// The JVM system properties mods read.
fn system_property(key: &str) -> Option<String> {
    Some(match key {
        "line.separator" => "\n".to_owned(),
        "file.separator" => "/".to_owned(),
        "path.separator" => ":".to_owned(),
        "file.encoding" | "sun.jnu.encoding" | "native.encoding" | "stdout.encoding" => "UTF-8".to_owned(),
        "java.version" | "java.specification.version" | "java.vm.specification.version" => "25".to_owned(),
        "java.vendor" | "java.vm.vendor" => "Calcite".to_owned(),
        "java.vm.name" => "Calcite (converted to Rust)".to_owned(),
        "os.name" => match std::env::consts::OS {
            "linux" => "Linux".to_owned(),
            "macos" => "Mac OS X".to_owned(),
            "windows" => "Windows".to_owned(),
            other => other.to_owned(),
        },
        "os.arch" => match std::env::consts::ARCH {
            "x86_64" => "amd64".to_owned(),
            other => other.to_owned(),
        },
        "user.dir" => std::env::current_dir().ok()?.display().to_string(),
        "user.home" => std::env::var("HOME").ok()?,
        "user.name" => std::env::var("USER").ok()?,
        "java.io.tmpdir" => std::env::temp_dir().display().to_string(),
        _ => return None,
    })
}

/// `Properties` is a map of strings with `getProperty`/`setProperty` and the `.properties` file format.
fn properties_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match name {
        "getProperty" => |rt, _, args| {
            let get = map_method("get", "(Ljava/lang/Object;)Ljava/lang/Object;").expect("map get");
            let found = get(rt, "(Ljava/lang/Object;)Ljava/lang/Object;", &args[..2])?;
            Ok(if found.r().is_some() { found } else { args.get(2).cloned().unwrap_or_else(Value::null) })
        },
        "setProperty" => |rt, _, args| map_put(rt, args, &args[1], &args[2], false),
        "stringPropertyNames" | "propertyNames" | "keys" => |rt, _, args| Ok(Value::of(Obj::new(Kind::Set(map_entries(rt, args)?.1.into_iter().map(|(key, _)| key).collect())))),
        "load" => |rt, _, args| {
            let text = crate::bytes::take_text(rt, &args[1])?;
            let mut logical = String::new();
            for raw in text.lines() {
                let line = raw.trim_start();
                if logical.is_empty() && (line.is_empty() || line.starts_with('#') || line.starts_with('!')) {
                    continue;
                }
                // A line ending in an odd number of backslashes continues on the next.
                let trailing = line.chars().rev().take_while(|c| *c == '\\').count();
                if trailing % 2 == 1 {
                    logical.push_str(&line[..line.len() - 1]);
                    continue;
                }
                logical.push_str(line);
                let (key, value) = split_property(&logical);
                map_put(rt, args, &string(key), &string(value), false)?;
                logical.clear();
            }
            Ok(Value::Void)
        },
        "store" => |rt, _, args| {
            let (_, entries) = map_entries(rt, args)?;
            let mut text = String::new();
            if let Some(comment) = arg_str(args, 2) {
                text.push_str(&format!("#{comment}\n"));
            }
            for (key, value) in entries {
                let key = key.r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
                let value = value.r().map(|obj| text_of(rt, &obj)).unwrap_or_default();
                text.push_str(&format!("{}={}\n", escape_property(&key, true), escape_property(&value, false)));
            }
            let target = args[1].r().ok_or_else(|| rt.null_pointer())?;
            crate::io::write_text(rt, &target, &text)?;
            Ok(Value::Void)
        },
        _ => return map_method(name, descriptor),
    };
    Some(native)
}

fn split_property(line: &str) -> (String, String) {
    let mut key = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    key.push(unescape_property(next));
                }
            }
            '=' | ':' | ' ' | '\t' => {
                while chars.peek().is_some_and(|c| *c == ' ' || *c == '\t') {
                    chars.next();
                }
                if c.is_whitespace() && chars.peek().is_some_and(|c| *c == '=' || *c == ':') {
                    chars.next();
                    while chars.peek().is_some_and(|c| *c == ' ' || *c == '\t') {
                        chars.next();
                    }
                }
                break;
            }
            other => key.push(other),
        }
    }
    let mut value = String::new();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Some(decoded) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        value.push(decoded);
                    }
                }
                Some(next) => value.push(unescape_property(next)),
                None => {}
            }
        } else {
            value.push(c);
        }
    }
    (key, value)
}

fn unescape_property(c: char) -> char {
    match c {
        't' => '\t',
        'n' => '\n',
        'r' => '\r',
        'f' => '\u{c}',
        other => other,
    }
}

fn escape_property(text: &str, key: bool) -> String {
    let mut out = String::new();
    for (index, c) in text.chars().enumerate() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '=' | ':' | '#' | '!' => {
                out.push('\\');
                out.push(c);
            }
            ' ' if key || index == 0 => out.push_str("\\ "),
            c if (c as u32) > 0x7e || (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn local(rt: &Rt<'_>, args: &[Value]) -> JResult<Obj> {
    receiver(rt, args)
}

fn local_get(rt: &mut Rt<'_>, obj: &Obj, scoped: bool) -> JResult<Value> {
    let (current, initial) = match &*obj.borrow() {
        Kind::Local { value, initial, .. } => (value.clone(), initial.clone()),
        _ => (None, None),
    };
    if let Some(current) = current {
        return Ok(current);
    }
    if scoped {
        return Err(rt.throwable("java/util/NoSuchElementException", Some("ScopedValue not bound".to_owned())));
    }
    let made = match initial {
        Some(supplier) => rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?,
        None => Value::null(),
    };
    if let Kind::Local { value, .. } = &mut *obj.borrow_mut() {
        *value = Some(made.clone());
    }
    Ok(made)
}

/// Binds a carrier's values, runs `body`, then puts the previous values back, as `ScopedValue.where(...).run` does.
fn with_bindings(rt: &mut Rt<'_>, carrier: &Obj, body: &Obj, method: &'static str, descriptor: &'static str) -> JResult<Value> {
    let bindings = match &*carrier.borrow() {
        Kind::Carrier(bindings) => bindings.clone(),
        _ => Vec::new(),
    };
    let mut previous = Vec::new();
    for (key, bound) in &bindings {
        if let Kind::Local { value, .. } = &mut *key.borrow_mut() {
            previous.push((key.clone(), value.replace(bound.clone())));
        }
    }
    let result = rt.call_functional(body, method, descriptor, &[]);
    for (key, old) in previous.into_iter().rev() {
        if let Kind::Local { value, .. } = &mut *key.borrow_mut() {
            *value = old;
        }
    }
    result
}

fn local_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "<init>" => |_, _, args| {
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Local { value: None, initial: None, scoped: false });
            }
            Ok(Value::Void)
        },
        "withInitial" => |_, _, args| Ok(Value::of(Obj::new(Kind::Local { value: None, initial: args[0].r(), scoped: false }))),
        "newInstance" => |_, _, _| Ok(Value::of(Obj::new(Kind::Local { value: None, initial: None, scoped: true }))),
        "get" => |rt, _, args| {
            let obj = local(rt, args)?;
            let is_scoped = rt.class_name(&obj) == "java/lang/ScopedValue";
            local_get(rt, &obj, is_scoped)
        },
        "set" => |rt, _, args| {
            let obj = local(rt, args)?;
            if let Kind::Local { value, .. } = &mut *obj.borrow_mut() {
                *value = Some(args[1].clone());
            }
            Ok(Value::Void)
        },
        "remove" => |rt, _, args| {
            let obj = local(rt, args)?;
            if let Kind::Local { value, .. } = &mut *obj.borrow_mut() {
                *value = None;
            }
            Ok(Value::Void)
        },
        "isBound" => |rt, _, args| {
            let obj = local(rt, args)?;
            Ok(boolean(matches!(&*obj.borrow(), Kind::Local { value: Some(_), .. })))
        },
        "orElse" => |rt, _, args| {
            let obj = local(rt, args)?;
            let found = match &*obj.borrow() {
                Kind::Local { value: Some(value), .. } => Some(value.clone()),
                _ => None,
            };
            Ok(found.unwrap_or_else(|| args[1].clone()))
        },
        "orElseThrow" => |rt, _, args| {
            let obj = local(rt, args)?;
            let found = match &*obj.borrow() {
                Kind::Local { value: Some(value), .. } => Some(value.clone()),
                _ => None,
            };
            match found {
                Some(found) => Ok(found),
                None => {
                    let supplier = args[1].r().ok_or_else(|| rt.null_pointer())?;
                    let thrown = rt.call_functional(&supplier, "get", "()Ljava/lang/Object;", &[])?;
                    Err(crate::rt::Thrown(thrown.r().ok_or_else(|| rt.null_pointer())?))
                }
            }
        },
        "where" => |rt, _, args| {
            // `ScopedValue.where(key, value)` starts a carrier; `carrier.where(key, value)` adds to it.
            let first = args[0].r().ok_or_else(|| rt.null_pointer())?;
            let carrier = matches!(&*first.borrow(), Kind::Carrier(_));
            if carrier {
                let key = args[1].r().ok_or_else(|| rt.null_pointer())?;
                if let Kind::Carrier(bindings) = &mut *first.borrow_mut() {
                    bindings.push((key, args[2].clone()));
                }
                return Ok(args[0].clone());
            }
            Ok(Value::of(Obj::new(Kind::Carrier(vec![(first, args[1].clone())]))))
        },
        "run" => |rt, _, args| {
            let carrier = local(rt, args)?;
            let body = args[1].r().ok_or_else(|| rt.null_pointer())?;
            with_bindings(rt, &carrier, &body, "run", "()V")?;
            Ok(Value::Void)
        },
        "call" => |rt, _, args| {
            let carrier = local(rt, args)?;
            let body = args[1].r().ok_or_else(|| rt.null_pointer())?;
            with_bindings(rt, &carrier, &body, "call", "()Ljava/lang/Object;")
        },
        _ => return None,
    };
    Some(native)
}

/// `getResource` (a URL) or `getResourceAsStream` (a stream) over the mods' jar files: `null` when absent.
fn resource_lookup(rt: &mut Rt<'_>, path: &str, stream: bool) -> JResult<Value> {
    let Some(found) = crate::io::find_resource(rt, path) else {
        return Ok(Value::null());
    };
    if !stream {
        return Ok(found);
    }
    let open = crate::io::files_method("newInputStream", "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/InputStream;").expect("newInputStream");
    open(rt, "(Ljava/nio/file/Path;[Ljava/nio/file/OpenOption;)Ljava/io/InputStream;", &[found])
}

/// `removeAll` (keep the items not in the other collection) and `retainAll` (keep those in it).
fn filter_by(rt: &mut Rt<'_>, args: &[Value], keep_present: bool) -> JResult<Value> {
    let (obj, items) = list_items(rt, args)?;
    let others = crate::inherit::elements(rt, &args[1])?;
    let before = items.len();
    let mut kept = Vec::new();
    for item in items {
        let mut present = false;
        for other in &others {
            if equals(rt, &item, other)? {
                present = true;
                break;
            }
        }
        if present == keep_present {
            kept.push(item);
        }
    }
    let changed = kept.len() != before;
    set_items(&obj, kept);
    Ok(boolean(changed))
}

/// The providers of a service, as `ServiceLoader` finds them: every mod's `META-INF/services/<interface>` lists the
/// classes, each constructed with its no-argument constructor.
fn service_providers(rt: &mut Rt<'_>, interface: &str) -> JResult<Vec<Value>> {
    let file = format!("META-INF/services/{}", interface.replace('/', "."));
    let mut names = Vec::new();
    for def in &rt.state.mods {
        if let Some(bytes) = def.resource(&file) {
            for line in String::from_utf8_lossy(bytes).lines() {
                let name = line.split('#').next().unwrap_or_default().trim();
                if !name.is_empty() {
                    names.push(name.replace('.', "/"));
                }
            }
        }
    }
    let mut providers = Vec::new();
    for name in names {
        // A provider for another platform (the Forge class of a multi-loader mod) is simply absent here.
        if rt.state.class(&name).is_none() {
            continue;
        }
        let class = crate::mc::leak(name);
        let made = rt.new_object(class)?;
        rt.invoke(Call::Special, class, "<init>", "()V", &[Value::R(made.clone())])?;
        providers.push(Value::R(made));
    }
    Ok(providers)
}

/// `Collections.max` / `min`: the first of the greatest (or least) elements, by the comparator or natural order.
fn collection_extreme(rt: &mut Rt<'_>, descriptor: &str, args: &[Value], max: bool) -> JResult<Value> {
    let items = crate::inherit::elements(rt, &args[0])?;
    let comparator = if descriptor.contains("Comparator") { args.get(1).and_then(Value::r) } else { None };
    let mut best: Option<Value> = None;
    for item in items {
        best = Some(match best {
            None => item,
            Some(current) => {
                let order = match &comparator {
                    Some(comparator) => rt.call_functional(comparator, "compare", "(Ljava/lang/Object;Ljava/lang/Object;)I", &[item.clone(), current.clone()])?.i(),
                    None => compare_natural(rt, &item, &current)?,
                };
                if (max && order > 0) || (!max && order < 0) { item } else { current }
            }
        });
    }
    best.ok_or_else(|| rt.throwable("java/util/NoSuchElementException", None))
}

/// `Atomic*FieldUpdater`: atomic operations on a named field, which on one thread are plain reads and writes.
fn field_updater_method(name: &str) -> Option<Native> {
    fn target(rt: &Rt<'_>, args: &[Value]) -> JResult<(&'static str, &'static str, &'static str)> {
        let obj = receiver(rt, args)?;
        match &*obj.borrow() {
            Kind::FieldUpdater(class, field, descriptor) => Ok((class, field, descriptor)),
            _ => Err(rt.null_pointer()),
        }
    }
    fn read(rt: &mut Rt<'_>, args: &[Value]) -> JResult<Value> {
        let (class, field, descriptor) = target(rt, args)?;
        rt.get_field(class, field, descriptor, &args[1].r())
    }
    fn write(rt: &mut Rt<'_>, args: &[Value], value: Value) -> JResult<()> {
        let (class, field, _) = target(rt, args)?;
        rt.put_field(class, field, &args[1].r(), value)
    }
    fn bump(rt: &mut Rt<'_>, args: &[Value], delta: i64, return_new: bool) -> JResult<Value> {
        let current = read(rt, args)?;
        let updated = match &current {
            Value::J(number) => Value::J(number.wrapping_add(delta)),
            other => Value::I(other.i().wrapping_add(delta as i32)),
        };
        write(rt, args, updated.clone())?;
        Ok(if return_new { updated } else { current })
    }
    let native: Native = match name {
        "newUpdater" => |rt, _, args| {
            let class = match args[0].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Class(name) => name.clone(),
                    _ => return Err(rt.null_pointer()),
                },
                None => return Err(rt.null_pointer()),
            };
            let field = args.last().and_then(|value| value.r()).and_then(|obj| obj.as_str()).ok_or_else(|| rt.null_pointer())?;
            let info = rt.state.class(&class).ok_or_else(|| rt.throwable("java/lang/RuntimeException", Some(format!("no field {field} in {class}"))))?;
            let found = info.fields.iter().find(|candidate| candidate.name == field).ok_or_else(|| rt.throwable("java/lang/RuntimeException", Some(format!("java.lang.NoSuchFieldException: {field}"))))?;
            Ok(Value::of(Obj::new(Kind::FieldUpdater(info.name, found.name, found.descriptor))))
        },
        "get" | "getPlain" | "getAcquire" => |rt, _, args| read(rt, args),
        "set" | "lazySet" | "setPlain" | "setRelease" => |rt, _, args| {
            write(rt, args, args[2].clone())?;
            Ok(Value::Void)
        },
        "getAndSet" => |rt, _, args| {
            let previous = read(rt, args)?;
            write(rt, args, args[2].clone())?;
            Ok(previous)
        },
        "compareAndSet" | "weakCompareAndSet" | "weakCompareAndSetPlain" | "weakCompareAndSetVolatile" => |rt, _, args| {
            let current = read(rt, args)?;
            let same = match (&current, &args[2]) {
                (Value::R(left), Value::R(right)) => match (left, right) {
                    (Some(left), Some(right)) => left.identity() == right.identity(),
                    (None, None) => true,
                    _ => false,
                },
                (Value::J(left), right) => *left == right.j(),
                (left, right) => left.i() == right.i(),
            };
            if same {
                write(rt, args, args[3].clone())?;
            }
            Ok(boolean(same))
        },
        "incrementAndGet" => |rt, _, args| bump(rt, args, 1, true),
        "decrementAndGet" => |rt, _, args| bump(rt, args, -1, true),
        "getAndIncrement" => |rt, _, args| bump(rt, args, 1, false),
        "getAndDecrement" => |rt, _, args| bump(rt, args, -1, false),
        "addAndGet" => |rt, _, args| {
            let delta = if matches!(args[2], Value::J(_)) { args[2].j() } else { i64::from(args[2].i()) };
            bump(rt, args, delta, true)
        },
        "getAndAdd" => |rt, _, args| {
            let delta = if matches!(args[2], Value::J(_)) { args[2].j() } else { i64::from(args[2].i()) };
            bump(rt, args, delta, false)
        },
        _ => return None,
    };
    Some(native)
}

/// JDK enums Calcite has no model of beyond their constants: their names in declaration order.
pub fn jdk_enum_constants(owner: &str) -> Option<&'static [&'static str]> {
    Some(match owner {
        "java/math/RoundingMode" => &["UP", "DOWN", "CEILING", "FLOOR", "HALF_UP", "HALF_DOWN", "HALF_EVEN", "UNNECESSARY"],
        "java/time/DayOfWeek" => &["MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY"],
        "java/time/Month" => &["JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER"],
        "java/time/temporal/ChronoUnit" => &["NANOS", "MICROS", "MILLIS", "SECONDS", "MINUTES", "HOURS", "HALF_DAYS", "DAYS", "WEEKS", "MONTHS", "YEARS", "DECADES", "CENTURIES", "MILLENNIA", "ERAS", "FOREVER"],
        "java/lang/annotation/ElementType" => &["TYPE", "FIELD", "METHOD", "PARAMETER", "CONSTRUCTOR", "LOCAL_VARIABLE", "ANNOTATION_TYPE", "PACKAGE", "TYPE_PARAMETER", "TYPE_USE", "MODULE", "RECORD_COMPONENT"],
        "java/lang/annotation/RetentionPolicy" => &["SOURCE", "CLASS", "RUNTIME"],
        "java/nio/file/StandardOpenOption" => &["READ", "WRITE", "APPEND", "TRUNCATE_EXISTING", "CREATE", "CREATE_NEW", "DELETE_ON_CLOSE", "SPARSE", "SYNC", "DSYNC"],
        "java/nio/file/StandardCopyOption" => &["REPLACE_EXISTING", "COPY_ATTRIBUTES", "ATOMIC_MOVE"],
        "java/nio/file/LinkOption" => &["NOFOLLOW_LINKS"],
        "java/nio/file/FileVisitOption" => &["FOLLOW_LINKS"],
        "java/lang/Thread$State" => &["NEW", "RUNNABLE", "BLOCKED", "WAITING", "TIMED_WAITING", "TERMINATED"],
        "java/util/concurrent/TimeUnit" => return None,
        _ => return None,
    })
}

fn enum_name_of(rt: &Rt<'_>, args: &[Value]) -> JResult<String> {
    let obj = receiver(rt, args)?;
    let class = rt.class_name(&obj);
    Ok(class.rsplit_once('.').map_or(class.clone(), |(_, name)| name.to_owned()))
}

fn jdk_enum_method(owner: &str, name: &str) -> Option<Native> {
    jdk_enum_constants(owner)?;
    let native: Native = match name {
        "values" => |rt, descriptor, _| {
            let class = descriptor.trim_start_matches("()[L").trim_end_matches(';');
            let class = crate::mc::leak(class.to_owned());
            let mut constants = Vec::new();
            for constant in jdk_enum_constants(class).unwrap_or_default() {
                constants.push(rt.get_static(class, constant, &format!("L{class};"))?.r());
            }
            Ok(Value::of(Obj::new(Kind::Array(Array::Ref(class.to_owned(), constants)))))
        },
        "valueOf" => |rt, descriptor, args| {
            let class = descriptor.rsplit(")L").next().unwrap_or_default().trim_end_matches(';');
            let class = crate::mc::leak(class.to_owned());
            let wanted = arg_str(args, args.len() - 1).ok_or_else(|| rt.null_pointer())?;
            if !jdk_enum_constants(class).unwrap_or_default().contains(&wanted.as_str()) {
                return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("No enum constant {}.{wanted}", class.replace('/', ".")))));
            }
            rt.get_static(class, crate::mc::leak(wanted), &format!("L{class};"))
        },
        "name" | "toString" => |rt, _, args| Ok(string(enum_name_of(rt, args)?)),
        "ordinal" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let class = rt.class_name(&obj);
            let (owner, constant) = class.rsplit_once('.').unwrap_or((&class, ""));
            Ok(Value::I(jdk_enum_constants(owner).and_then(|names| names.iter().position(|known| *known == constant)).map_or(-1, |index| index as i32)))
        },
        "compareTo" => |rt, _, args| {
            let ordinal = |rt: &Rt<'_>, value: &Value| -> i32 {
                let Some(obj) = value.r() else { return -1 };
                let class = rt.class_name(&obj);
                let (owner, constant) = class.rsplit_once('.').unwrap_or((&class, ""));
                jdk_enum_constants(owner).and_then(|names| names.iter().position(|known| *known == constant)).map_or(-1, |index| index as i32)
            };
            Ok(Value::I(ordinal(rt, &args[0]) - ordinal(rt, &args[1])))
        },
        _ => return None,
    };
    Some(native)
}

/// Charsets: text is UTF-8 throughout, so a charset is its name and encoders and decoders pass text through.
fn charset_method(name: &str) -> Option<Native> {
    let native: Native = match name {
        "forName" | "defaultCharset" => |_, _, args| Ok(Value::of(Obj::new(Kind::Opaque(format!("java/nio/charset/StandardCharsets.{}", arg_str(args, 0).unwrap_or_else(|| "UTF_8".to_owned()).replace('-', "_").to_uppercase()))))),
        "name" | "displayName" | "toString" => |rt, _, args| Ok(string(enum_name_of(rt, args)?.replace('_', "-"))),
        "newDecoder" | "newEncoder" => |_, _, args| Ok(args[0].clone()),
        "isRegistered" | "canEncode" => |_, _, _| Ok(boolean(true)),
        "aliases" => |_, _, _| Ok(Value::of(Obj::new(Kind::Set(Vec::new())))),
        _ => return None,
    };
    Some(native)
}

fn char_units(code_point: i32) -> Vec<u16> {
    char::from_u32(code_point as u32).map_or_else(|| vec![code_point as u16], |c| c.encode_utf16(&mut [0; 2]).to_vec())
}

/// The first index at or after `from` (or the last at or before it) where `needle` starts, or -1.
fn find_units(units: &[u16], needle: &[u16], from: usize, backwards: bool) -> i32 {
    if needle.len() > units.len() {
        return -1;
    }
    let last_start = units.len() - needle.len();
    if backwards {
        let start = from.min(last_start);
        (0..=start).rev().find(|at| units[*at..*at + needle.len()] == *needle).map_or(-1, |at| at as i32)
    } else {
        (from.min(units.len())..=last_start).find(|at| units[*at..*at + needle.len()] == *needle).map_or(-1, |at| at as i32)
    }
}

/// `AtomicReferenceArray` and friends: an array, read and written in place.
fn atomic_array_method(owner: &str, name: &str) -> Option<Native> {
    fn slot(rt: &Rt<'_>, args: &[Value]) -> JResult<(Obj, usize)> {
        let obj = receiver(rt, args)?;
        let length = match &*obj.borrow() {
            Kind::Array(array) => array.len(),
            _ => 0,
        };
        let index = args[1].i();
        if index < 0 || index as usize >= length {
            return Err(rt.throwable("java/lang/IndexOutOfBoundsException", Some(format!("index {index}"))));
        }
        Ok((obj, index as usize))
    }
    fn read(rt: &Rt<'_>, args: &[Value]) -> JResult<Value> {
        let (obj, index) = slot(rt, args)?;
        let value = match &*obj.borrow() {
            Kind::Array(array) => array.get(index),
            _ => Value::null(),
        };
        Ok(value)
    }
    fn write(rt: &Rt<'_>, args: &[Value], value: Value) -> JResult<()> {
        let (obj, index) = slot(rt, args)?;
        rt.array_store(&Some(obj), index as i32, value)
    }
    fn bump(rt: &Rt<'_>, args: &[Value], delta: i64, return_new: bool) -> JResult<Value> {
        let current = read(rt, args)?;
        let updated = match &current {
            Value::J(number) => Value::J(number.wrapping_add(delta)),
            other => Value::I(other.i().wrapping_add(delta as i32)),
        };
        write(rt, args, updated.clone())?;
        Ok(if return_new { updated } else { current })
    }
    let native: Native = match name {
        "<init>" => |rt, descriptor, args| {
            let array = if descriptor.starts_with("(I)") {
                let length = args[1].i().max(0) as usize;
                match rt.class_name(&receiver(rt, args)?).as_str() {
                    "java/util/concurrent/atomic/AtomicIntegerArray" => Array::Int(vec![0; length]),
                    "java/util/concurrent/atomic/AtomicLongArray" => Array::Long(vec![0; length]),
                    _ => Array::Ref("java/lang/Object".to_owned(), vec![None; length]),
                }
            } else {
                match args[1].r() {
                    Some(source) => match &*source.borrow() {
                        Kind::Array(array) => array.duplicate(),
                        _ => Array::Ref("java/lang/Object".to_owned(), Vec::new()),
                    },
                    None => return Err(rt.null_pointer()),
                }
            };
            if let Some(obj) = args[0].r() {
                obj.replace(Kind::Array(array));
            }
            Ok(Value::Void)
        },
        "length" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            let length = match &*obj.borrow() {
                Kind::Array(array) => array.len(),
                _ => 0,
            };
            Ok(Value::I(length as i32))
        },
        "get" | "getPlain" | "getAcquire" | "getOpaque" => |rt, _, args| read(rt, args),
        "set" | "lazySet" | "setPlain" | "setRelease" | "setOpaque" => |rt, _, args| {
            write(rt, args, args[2].clone())?;
            Ok(Value::Void)
        },
        "getAndSet" => |rt, _, args| {
            let previous = read(rt, args)?;
            write(rt, args, args[2].clone())?;
            Ok(previous)
        },
        "compareAndSet" | "weakCompareAndSet" | "weakCompareAndSetPlain" | "weakCompareAndSetVolatile" => |rt, _, args| {
            let current = read(rt, args)?;
            let same = match (&current, &args[2]) {
                (Value::R(Some(left)), Value::R(Some(right))) => left.identity() == right.identity(),
                (Value::R(None), Value::R(None)) => true,
                (Value::J(left), right) => *left == right.j(),
                (Value::R(_), _) | (_, Value::R(_)) => false,
                (left, right) => left.i() == right.i(),
            };
            if same {
                write(rt, args, args[3].clone())?;
            }
            Ok(boolean(same))
        },
        "incrementAndGet" => |rt, _, args| bump(rt, args, 1, true),
        "decrementAndGet" => |rt, _, args| bump(rt, args, -1, true),
        "getAndIncrement" => |rt, _, args| bump(rt, args, 1, false),
        "getAndDecrement" => |rt, _, args| bump(rt, args, -1, false),
        "addAndGet" => |rt, _, args| bump(rt, args, if matches!(args[2], Value::J(_)) { args[2].j() } else { i64::from(args[2].i()) }, true),
        "getAndAdd" => |rt, _, args| bump(rt, args, if matches!(args[2], Value::J(_)) { args[2].j() } else { i64::from(args[2].i()) }, false),
        "toString" => |rt, _, args| {
            let obj = receiver(rt, args)?;
            Ok(string(text_of(rt, &obj)))
        },
        _ => return None,
    };
    let _ = owner;
    Some(native)
}

fn hex_format(rt: &Rt<'_>, args: &[Value]) -> JResult<(bool, String, String, String)> {
    let obj = receiver(rt, args)?;
    let parts = match &*obj.borrow() {
        Kind::Hex { upper, delimiter, prefix, suffix } => (*upper, delimiter.clone(), prefix.clone(), suffix.clone()),
        _ => (false, String::new(), String::new(), String::new()),
    };
    Ok(parts)
}

fn hex_value(upper: bool, delimiter: String, prefix: String, suffix: String) -> Value {
    Value::of(Obj::new(Kind::Hex { upper, delimiter, prefix, suffix }))
}

fn hex_digits(value: u64, digits: usize, upper: bool) -> String {
    let text = format!("{value:0digits$x}");
    let text = &text[text.len() - digits..];
    if upper { text.to_uppercase() } else { text.to_owned() }
}

/// `java.util.HexFormat`.
fn hex_method(name: &str, descriptor: &str) -> Option<Native> {
    let native: Native = match (name, descriptor) {
        ("of", _) => |_, _, _| Ok(hex_value(false, String::new(), String::new(), String::new())),
        ("ofDelimiter", _) => |_, _, args| Ok(hex_value(false, arg_str(args, 0).unwrap_or_default(), String::new(), String::new())),
        ("withUpperCase", _) => |rt, _, args| {
            let (_, delimiter, prefix, suffix) = hex_format(rt, args)?;
            Ok(hex_value(true, delimiter, prefix, suffix))
        },
        ("withLowerCase", _) => |rt, _, args| {
            let (_, delimiter, prefix, suffix) = hex_format(rt, args)?;
            Ok(hex_value(false, delimiter, prefix, suffix))
        },
        ("withDelimiter", _) => |rt, _, args| {
            let (upper, _, prefix, suffix) = hex_format(rt, args)?;
            Ok(hex_value(upper, arg_str(args, 1).unwrap_or_default(), prefix, suffix))
        },
        ("withPrefix", _) => |rt, _, args| {
            let (upper, delimiter, _, suffix) = hex_format(rt, args)?;
            Ok(hex_value(upper, delimiter, arg_str(args, 1).unwrap_or_default(), suffix))
        },
        ("withSuffix", _) => |rt, _, args| {
            let (upper, delimiter, prefix, _) = hex_format(rt, args)?;
            Ok(hex_value(upper, delimiter, prefix, arg_str(args, 1).unwrap_or_default()))
        },
        ("isUpperCase", _) => |rt, _, args| Ok(boolean(hex_format(rt, args)?.0)),
        ("toHexDigits", "(B)Ljava/lang/String;") => |rt, _, args| Ok(string(hex_digits(u64::from(args[1].i() as u8), 2, hex_format(rt, args)?.0))),
        ("toHexDigits", "(C)Ljava/lang/String;" | "(S)Ljava/lang/String;") => |rt, _, args| Ok(string(hex_digits(u64::from(args[1].i() as u16), 4, hex_format(rt, args)?.0))),
        ("toHexDigits", "(I)Ljava/lang/String;") => |rt, _, args| Ok(string(hex_digits(u64::from(args[1].i() as u32), 8, hex_format(rt, args)?.0))),
        ("toHexDigits", "(J)Ljava/lang/String;") => |rt, _, args| Ok(string(hex_digits(args[1].j() as u64, 16, hex_format(rt, args)?.0))),
        ("toHexDigits", "(JI)Ljava/lang/String;") => |rt, _, args| Ok(string(hex_digits(args[1].j() as u64, args[2].i().clamp(0, 16) as usize, hex_format(rt, args)?.0))),
        ("formatHex", "([B)Ljava/lang/String;") => |rt, _, args| {
            let (upper, delimiter, prefix, suffix) = hex_format(rt, args)?;
            let bytes = match args[1].r() {
                Some(obj) => match &*obj.borrow() {
                    Kind::Array(crate::value::Array::Byte(bytes)) => bytes.clone(),
                    _ => Vec::new(),
                },
                None => return Err(rt.null_pointer()),
            };
            let parts: Vec<String> = bytes.iter().map(|byte| format!("{prefix}{}{suffix}", hex_digits(u64::from(*byte as u8), 2, upper))).collect();
            Ok(string(parts.join(&delimiter)))
        },
        ("parseHex", _) => |rt, _, args| {
            let (_, delimiter, prefix, suffix) = hex_format(rt, args)?;
            let text = arg_str(args, 1).unwrap_or_default();
            let mut bytes = Vec::new();
            let mut rest = text.as_str();
            while !rest.is_empty() {
                rest = rest.strip_prefix(prefix.as_str()).unwrap_or(rest);
                let (digits, after) = rest.split_at(rest.len().min(2));
                let byte = u8::from_str_radix(digits, 16).map_err(|_| rt.throwable("java/lang/IllegalArgumentException", Some(format!("not hexadecimal: {digits}"))))?;
                bytes.push(byte as i8);
                rest = after.strip_prefix(suffix.as_str()).unwrap_or(after);
                rest = rest.strip_prefix(delimiter.as_str()).unwrap_or(rest);
            }
            Ok(Value::of(Obj::new(Kind::Array(crate::value::Array::Byte(bytes)))))
        },
        ("isHexDigit", _) => |_, _, args| Ok(boolean(char::from_u32(args[0].i() as u32).is_some_and(|c| c.is_ascii_hexdigit()))),
        ("fromHexDigit", _) => |rt, _, args| char::from_u32(args[0].i() as u32).and_then(|c| c.to_digit(16)).map(|digit| Value::I(digit as i32)).ok_or_else(|| rt.throwable("java/lang/NumberFormatException", Some("not a hexadecimal digit".to_owned()))),
        ("fromHexDigits", "(Ljava/lang/CharSequence;)I") => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            if text.len() > 8 {
                return Err(rt.throwable("java/lang/IllegalArgumentException", Some(format!("string length greater than 8: {}", text.len()))));
            }
            u32::from_str_radix(&text, 16).map(|value| Value::I(value as i32)).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("not hexadecimal: {text}"))))
        },
        ("fromHexDigitsToLong", "(Ljava/lang/CharSequence;)J") => |rt, _, args| {
            let text = arg_str(args, 0).unwrap_or_default();
            u64::from_str_radix(&text, 16).map(|value| Value::J(value as i64)).map_err(|_| rt.throwable("java/lang/NumberFormatException", Some(format!("not hexadecimal: {text}"))))
        },
        _ => return None,
    };
    Some(native)
}

fn uuid_of(rt: &Rt<'_>, args: &[Value]) -> JResult<u128> {
    let obj = receiver(rt, args)?;
    let id = match &*obj.borrow() {
        Kind::Uuid(id) => *id,
        _ => return Err(rt.throwable("java/lang/ClassCastException", Some("not a UUID".to_owned()))),
    };
    Ok(id)
}

/// MD5, for `UUID.nameUUIDFromBytes` (offline player UUIDs are made this way).
pub fn md5(input: &[u8]) -> [u8; 16] {
    const SHIFTS: [u32; 64] = [7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21];
    let constants: Vec<u32> = (0..64).map(|index: i32| (f64::from(index + 1).sin().abs() * 4_294_967_296.0) as u32).collect();
    let mut message = input.to_vec();
    let bit_length = (input.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) = (0x6745_2301u32, 0xefcd_ab89u32, 0x98ba_dcfeu32, 0x1032_5476u32);
    for chunk in message.chunks(64) {
        let words: Vec<u32> = chunk.chunks(4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]])).collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for index in 0..64 {
            let (f, g) = match index / 16 {
                0 => ((b & c) | (!b & d), index),
                1 => ((d & b) | (!d & c), (5 * index + 1) % 16),
                2 => (b ^ c ^ d, (3 * index + 5) % 16),
                _ => (c ^ (b | !d), (7 * index) % 16),
            };
            let rotated = a.wrapping_add(f).wrapping_add(constants[index]).wrapping_add(words[g]).rotate_left(SHIFTS[index]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(rotated);
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (index, word) in [a0, b0, c0, d0].iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

/// `Arrays.deepToString`: nested arrays printed as lists too.
fn deep_text(rt: &mut Rt<'_>, value: &Value) -> String {
    let Some(obj) = value.r() else { return "null".to_owned() };
    let items = match &*obj.borrow() {
        Kind::Array(items) => Some(items.values()),
        _ => None,
    };
    match items {
        Some(items) => {
            let parts: Vec<String> = items.iter().map(|item| deep_text(rt, item)).collect();
            format!("[{}]", parts.join(", "))
        }
        None => text_of_value(rt, value),
    }
}

/// `Character.isWhitespace`: space separators other than the no-break ones, and the ASCII and separator controls.
fn java_whitespace(code_point: i32) -> bool {
    match code_point {
        0x09..=0x0D | 0x1C..=0x1F => true,
        0x00A0 | 0x2007 | 0x202F => false,
        _ => char::from_u32(code_point as u32).is_some_and(|c| c.is_whitespace() && !c.is_control()),
    }
}

/// Maps one code point's case to one code point, as `Character.toUpperCase` and `toLowerCase` do: a mapping that
/// would give several characters (ß to SS) leaves the character alone.
fn single_case(code_point: i32, upper: bool) -> i32 {
    let Some(c) = char::from_u32(code_point as u32) else {
        return code_point;
    };
    let mut mapped: Vec<char> = if upper { c.to_uppercase().collect() } else { c.to_lowercase().collect() };
    if mapped.len() == 1 { mapped.pop().map_or(code_point, |m| m as i32) } else { code_point }
}

/// An operation done on a list's own elements, without copying them; `None` when the receiver is not a plain list
/// or the operation declines (an index out of range, say), and the general path then runs and raises what Java does.
fn in_list(args: &[Value], operation: impl FnOnce(&mut Vec<Value>) -> Option<Value>) -> Option<Value> {
    let obj = args.first().and_then(Value::r)?;
    match &mut *obj.borrow_mut() {
        Kind::List(items) => operation(items),
        _ => None,
    }
}
